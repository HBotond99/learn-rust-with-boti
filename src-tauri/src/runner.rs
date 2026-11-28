//! Task runner: turns (learner code + hidden tests) into a cargo project and runs it.
//!
//! Layout inside the app data dir:
//! ```text
//! tasks/<task-id>/Cargo.toml
//! tasks/<task-id>/src/lib.rs       <- learner code
//! tasks/<task-id>/tests/check.rs   <- hidden tests
//! viz/<task-id>/*.json             <- visual output written by tests (plots, images)
//! run/<task-id>/src/main.rs        <- learner code, built as a program for "▶ Run"
//! target/                          <- shared target dir, so deps/std build once
//! ```

use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(90);
/// The learner's program itself (after compiling) gets far less: endless loops are a classic.
const PROGRAM_TIMEOUT: Duration = Duration::from_secs(10);
/// Keep a runaway `println!` loop from flooding the UI.
const MAX_OUTPUT: usize = 100_000;

#[derive(Serialize, Default)]
pub struct Diagnostic {
    pub level: String,
    pub message: String,
    pub rendered: String,
    /// true when the primary span is in the learner's file (src/lib.rs, or src/main.rs for "▶ Run")
    pub in_user_code: bool,
    pub line_start: u32,
    pub col_start: u32,
    pub line_end: u32,
    pub col_end: u32,
}

#[derive(Serialize)]
pub struct TestResult {
    pub name: String,
    pub passed: bool,
    pub output: String,
}

#[derive(Serialize, Default)]
pub struct RunResult {
    pub compiled: bool,
    pub timed_out: bool,
    pub diagnostics: Vec<Diagnostic>,
    pub tests: Vec<TestResult>,
    pub viz: Vec<serde_json::Value>,
    pub log: String,
    pub duration_ms: u128,
    /// Set for "▶ Run" (program mode) instead of test mode.
    pub program: Option<ProgramOutput>,
    /// Interactive "▶ Run" in the desktop app / dev server: id of the started program session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<u64>,
    /// Path of the built program (dev-server build mode only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
}

#[derive(Serialize, Default)]
pub struct ProgramOutput {
    pub stdout: String,
    pub stderr: String,
    /// None when killed (timeout) or no exit code available
    pub exit_code: Option<i32>,
    pub timed_out: bool,
}

pub struct Finished {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
}

/// Run a command to completion (or kill it after `timeout`), draining both pipes on threads
/// so a chatty process can't dead-lock on a full pipe.
pub fn run_with_timeout(mut cmd: Command, timeout: Duration) -> Result<Finished, String> {
    let started = Instant::now();
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start {:?}: {e}. Is Rust installed (https://rustup.rs)?", cmd.get_program()))?;
    let mut out_pipe = child.stdout.take().unwrap();
    let mut err_pipe = child.stderr.take().unwrap();
    let out_t = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = out_pipe.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    });
    let err_t = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err_pipe.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    });
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st),
            Ok(None) if started.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                timed_out = true;
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e.to_string()),
        }
    };
    Ok(Finished {
        stdout: out_t.join().unwrap_or_default(),
        stderr: err_t.join().unwrap_or_default(),
        exit_code: status.and_then(|s| s.code()),
        timed_out,
    })
}

fn truncate(mut s: String) -> String {
    if s.len() > MAX_OUTPUT {
        let mut cut = MAX_OUTPUT;
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        s.truncate(cut);
        s.push_str("
… output truncated (more than 100 kB)");
    }
    s
}

/// "▶ Run" (non-interactive, used by the CLI): build the program and run it with no stdin.
pub fn run_program(data: &Path, task_id: &str, code: &str) -> Result<RunResult, String> {
    let started = Instant::now();
    let mut result = build_program(data, task_id, code)?;
    if let Some(exe) = result.exe.take() {
        let p = run_with_timeout(program_command(&exe), PROGRAM_TIMEOUT)?;
        result.program = Some(ProgramOutput {
            stdout: truncate(p.stdout),
            stderr: truncate(p.stderr),
            exit_code: p.exit_code,
            timed_out: p.timed_out,
        });
    }
    result.duration_ms = started.elapsed().as_millis();
    Ok(result)
}

/// The command that starts a built learner program (no console window on Windows).
pub fn program_command(exe: &str) -> Command {
    let mut cmd = Command::new(exe);
    hide_window(&mut cmd);
    if let Some(dir) = Path::new(exe).parent() {
        cmd.current_dir(dir);
    }
    cmd.env("RUST_BACKTRACE", "0");
    cmd
}

/// The `boti` module (charts and sliders for ▶ Run), appended after the learner's code so their
/// line numbers stay the same. Added for Check too: a main() that draws charts must still compile there.
pub const PRELUDE: &str = include_str!("boti_prelude.rs");

/// The environment variable boti::slider(name, …) reads (same rule as `env_key` in boti_prelude.rs).
#[allow(dead_code)] // used by the desktop app, not by runner-cli
pub fn slider_env_key(name: &str) -> String {
    let id: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    format!("BOTI_SLIDER_{id}")
}

pub fn with_prelude(code: &str) -> String {
    format!("{}\n{}", code.trim_end(), PRELUDE)
}

/// Build the learner's code as a binary (src/main.rs). On success `exe` holds the program's path.
pub fn build_program(data: &Path, task_id: &str, code: &str) -> Result<RunResult, String> {
    let started = Instant::now();
    let id = safe_id(task_id);
    let proj = data.join("run").join(&id);
    fs::create_dir_all(proj.join("src")).map_err(|e| e.to_string())?;
    fs::write(
        proj.join("Cargo.toml"),
        "[package]
name = \"program\"
version = \"0.1.0\"
edition = \"2024\"

[dependencies]
",
    )
    .map_err(|e| e.to_string())?;
    fs::write(proj.join("src").join("main.rs"), with_prelude(code)).map_err(|e| e.to_string())?;

    let mut build = cargo_command();
    build
        .current_dir(&proj)
        .env("CARGO_TARGET_DIR", data.join("target"))
        .env("CARGO_TERM_COLOR", "never")
        .args(["build", "--message-format=json"]);
    let b = run_with_timeout(build, TIMEOUT)?;

    let mut result = parse_output(&b.stdout);
    result.timed_out = b.timed_out;
    result.log = b.stderr;
    // The built executable's path is in the compiler-artifact message.
    let exe = b
        .stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["reason"] == "compiler-artifact")
        .find_map(|v| v["executable"].as_str().map(str::to_string));

    if result.compiled && !b.timed_out {
        result.exe = exe;
    }
    result.duration_ms = started.elapsed().as_millis();
    Ok(result)
}

/// `cargo`/`rustc` from PATH, or from rustup's default `~/.cargo/bin` when PATH doesn't have it yet
/// (rustup only updates PATH for programs started *after* the install).
pub fn tool(name: &str) -> std::path::PathBuf {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let on_path = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(&exe).is_file()))
        .unwrap_or(false);
    if !on_path {
        let home = std::env::var_os("CARGO_HOME").map(std::path::PathBuf::from).or_else(|| {
            std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .map(|h| std::path::PathBuf::from(h).join(".cargo"))
        });
        if let Some(candidate) = home.map(|h| h.join("bin").join(&exe)).filter(|c| c.is_file()) {
            return candidate;
        }
    }
    exe.into()
}

/// No console window flashing up for child processes on Windows.
pub fn hide_window(_cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        _cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
}

/// A rustup tool (`cargo`, `rust-analyzer`, `rustup`) with `~/.cargo/bin` first on the child's PATH.
#[allow(dead_code)] // used by the desktop app, not by the CLI
pub fn tool_command(name: &str) -> Command {
    let mut cmd = Command::new(tool(name));
    if let Some(dir) = tool(name).parent().filter(|d| !d.as_os_str().is_empty()) {
        let mut paths: Vec<_> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
        paths.insert(0, dir.to_path_buf());
        if let Ok(joined) = std::env::join_paths(paths) {
            cmd.env("PATH", joined);
        }
    }
    hide_window(&mut cmd);
    cmd
}

fn cargo_command() -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(tool("cargo"));
    // cargo itself needs to find rustc: make sure ~/.cargo/bin is on the child's PATH
    if let Some(dir) = tool("cargo").parent().filter(|d| !d.as_os_str().is_empty()) {
        let mut paths: Vec<_> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
        paths.insert(0, dir.to_path_buf());
        if let Ok(joined) = std::env::join_paths(paths) {
            cmd.env("PATH", joined);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn toolchain_version() -> String {
    let mut cmd = Command::new(tool("rustc"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.arg("--version").output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => "rustc not found — install Rust from https://rustup.rs".into(),
    }
}

fn safe_id(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

pub fn run_task(data: &Path, task_id: &str, lib_rs: &str, tests_rs: &str) -> Result<RunResult, String> {
    let started = Instant::now();
    let id = safe_id(task_id);
    let proj = data.join("tasks").join(&id);
    let viz_dir = data.join("viz").join(&id);
    let target = data.join("target");

    fs::create_dir_all(proj.join("src")).map_err(|e| e.to_string())?;
    fs::create_dir_all(proj.join("tests")).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&viz_dir);
    fs::create_dir_all(&viz_dir).map_err(|e| e.to_string())?;

    fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"task\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(proj.join("src").join("lib.rs"), with_prelude(lib_rs)).map_err(|e| e.to_string())?;
    fs::write(proj.join("tests").join("check.rs"), tests_rs).map_err(|e| e.to_string())?;

    let mut cmd = cargo_command();
    cmd.current_dir(&proj)
        .env("CARGO_TARGET_DIR", &target)
        .env("VIZ_OUT", &viz_dir)
        .env("CARGO_TERM_COLOR", "never")
        .args(["test", "--no-fail-fast", "--message-format=json", "--", "--test-threads=1"]);
    let Finished { stdout, stderr, timed_out, .. } = run_with_timeout(cmd, TIMEOUT)?;

    let mut result = parse_output(&stdout);
    result.timed_out = timed_out;
    result.log = stderr;
    result.viz = read_viz(&viz_dir);
    result.duration_ms = started.elapsed().as_millis();
    Ok(result)
}

fn parse_output(stdout: &str) -> RunResult {
    let mut r = RunResult::default();
    let mut build_failed = false;
    let mut test_lines: Vec<&str> = Vec::new();

    for line in stdout.lines() {
        if line.starts_with('{') {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                match v["reason"].as_str() {
                    Some("compiler-message") => {
                        if let Some(d) = to_diagnostic(&v["message"]) {
                            r.diagnostics.push(d);
                        }
                        continue;
                    }
                    Some("build-finished") => {
                        build_failed = v["success"].as_bool() == Some(false);
                        continue;
                    }
                    Some(_) => continue,
                    None => {}
                }
            }
        }
        test_lines.push(line);
    }

    // `test name ... ok` / `test name ... FAILED`
    for line in &test_lines {
        if let Some(rest) = line.strip_prefix("test ") {
            if let Some((name, status)) = rest.rsplit_once(" ... ") {
                let status = status.trim();
                if status == "ok" || status == "FAILED" {
                    r.tests.push(TestResult {
                        name: name.trim().to_string(),
                        passed: status == "ok",
                        output: String::new(),
                    });
                }
            }
        }
    }

    // failure details:  ---- name stdout ----  ...until next ---- or "failures:"
    let mut current: Option<String> = None;
    let mut buf = String::new();
    let flush = |name: &Option<String>, buf: &mut String, tests: &mut Vec<TestResult>| {
        if let Some(n) = name {
            if let Some(t) = tests.iter_mut().find(|t| &t.name == n) {
                t.output = buf.trim().to_string();
            }
        }
        buf.clear();
    };
    for line in &test_lines {
        if let Some(rest) = line.strip_prefix("---- ") {
            flush(&current, &mut buf, &mut r.tests);
            current = rest.strip_suffix(" stdout ----").map(|s| s.to_string());
        } else if line.trim() == "failures:" || line.starts_with("test result:") {
            flush(&current, &mut buf, &mut r.tests);
            current = None;
        } else if current.is_some() {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    flush(&current, &mut buf, &mut r.tests);

    r.compiled = !build_failed && !r.diagnostics.iter().any(|d| d.level == "error");
    r
}

fn to_diagnostic(msg: &serde_json::Value) -> Option<Diagnostic> {
    let level = msg["level"].as_str()?.to_string();
    if level == "failure-note" {
        return None;
    }
    let rendered = msg["rendered"].as_str().unwrap_or_default().to_string();
    let message = msg["message"].as_str().unwrap_or_default().to_string();
    // "aborting due to N previous errors" carries no span — keep it out of the list
    if message.starts_with("aborting due to") {
        return None;
    }
    // A `fn main` written for "▶ Run" is unused when the code is built as a library for the tests.
    if message == "function `main` is never used" {
        return None;
    }
    let mut d = Diagnostic { level, message, rendered, ..Default::default() };
    if let Some(spans) = msg["spans"].as_array() {
        if let Some(s) = spans.iter().find(|s| s["is_primary"].as_bool() == Some(true)) {
            let file = s["file_name"].as_str().unwrap_or_default().replace('\\', "/");
            d.in_user_code = file.ends_with("src/lib.rs") || file.ends_with("src/main.rs");
            d.line_start = s["line_start"].as_u64().unwrap_or(1) as u32;
            d.col_start = s["column_start"].as_u64().unwrap_or(1) as u32;
            d.line_end = s["line_end"].as_u64().unwrap_or(1) as u32;
            d.col_end = s["column_end"].as_u64().unwrap_or(1) as u32;
        }
    }
    Some(d)
}

fn read_viz(dir: &Path) -> Vec<serde_json::Value> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// End-to-end: runs real cargo on a lesson. Slow, so opt-in:
    /// `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn runs_a_real_lesson() {
        let data = std::env::temp_dir().join("lrwb-runner-test");
        let check = include_str!("../../content/lessons/ch03-types/check.rs");

        let starter = include_str!("../../content/lessons/ch03-types/starter.rs");
        let r = run_task(&data, "ch03-types", starter, check).unwrap();
        assert!(r.compiled, "starter compiles (with todo!s)");
        assert!(r.tests.iter().any(|t| !t.passed));
        assert!(r.tests.iter().find(|t| !t.passed).unwrap().output.contains("not yet implemented")
            || r.tests.iter().any(|t| t.output.contains("overflow")));

        let solution = include_str!("../../tools/solutions/ch03-types.rs");
        let r = run_task(&data, "ch03-types", solution, check).unwrap();
        assert!(r.tests.len() >= 9 && r.tests.iter().all(|t| t.passed));
        assert!(r.viz.len() == 2, "image + plot written");

        let broken = "pub fn adc_to_millivolts(raw: u16) -> u32 { raw * 3300 / 4095 }";
        let r = run_task(&data, "ch03-types", broken, check).unwrap();
        assert!(!r.compiled);
        let e = r.diagnostics.iter().find(|d| d.in_user_code && d.level == "error").expect("user error");
        assert_eq!(e.line_start, 1);
    }

    #[test]
    fn parses_test_lines_and_failures() {
        let out = "\nrunning 2 tests\ntest a ... ok\ntest b ... FAILED\n\nfailures:\n\n---- b stdout ----\nthread 'b' panicked at tests/check.rs:3:5:\nboom\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed";
        let r = parse_output(out);
        assert_eq!(r.tests.len(), 2);
        assert!(r.tests[0].passed);
        assert!(!r.tests[1].passed);
        assert!(r.tests[1].output.contains("boom"));
        assert!(r.compiled);
    }
}

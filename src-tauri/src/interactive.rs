//! Long-running child processes the UI talks to while they run:
//! * the learner's program for "▶ Run" — output streams to the console, typed lines go to its stdin;
//! * rust-analyzer — the language server behind autocomplete, hover and signature help.
//!
//! Both stream to the frontend as Tauri events and take input through commands.

use serde::Serialize;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

use crate::runner;

/// A runaway `println!` loop is stopped after this much output.
const MAX_OUTPUT: usize = 1_000_000;

// ---------------------------------------------------------------- learner program

#[derive(Clone, Serialize)]
struct OutEvent {
    id: u64,
    stream: &'static str,
    text: String,
}

#[derive(Clone, Serialize)]
struct ExitEvent {
    id: u64,
    exit_code: Option<i32>,
    killed: bool,
}

struct Running {
    id: u64,
    child: Arc<Mutex<Child>>,
    stdin: Option<ChildStdin>,
    killed: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct Programs {
    current: Mutex<Option<Running>>,
    next_id: AtomicU64,
}

impl Programs {
    /// Kill the running program, if any. Needed before every build too: Windows can't
    /// overwrite an .exe that is still running.
    pub fn stop(&self) {
        if let Some(r) = self.current.lock().unwrap().take() {
            r.killed.store(true, Ordering::SeqCst);
            let mut child = r.child.lock().unwrap();
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    pub fn start(&self, app: AppHandle, mut cmd: Command) -> Result<u64, String> {
        self.stop();
        let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("could not start the program: {e}"))?;
        let stdin = child.stdin.take();
        let out = child.stdout.take().unwrap();
        let err = child.stderr.take().unwrap();
        let child = Arc::new(Mutex::new(child));
        let killed = Arc::new(AtomicBool::new(false));
        let total = Arc::new(AtomicUsize::new(0));

        let pump = |mut pipe: Box<dyn Read + Send>, stream: &'static str| {
            let (app, child, total, killed) = (app.clone(), child.clone(), total.clone(), killed.clone());
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let mut pending: Vec<u8> = Vec::new(); // an incomplete UTF-8 sequence at a chunk border
                loop {
                    let n = match pipe.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => n,
                    };
                    pending.extend_from_slice(&buf[..n]);
                    let valid = match std::str::from_utf8(&pending) {
                        Ok(_) => pending.len(),
                        Err(e) if e.error_len().is_none() => e.valid_up_to(), // wait for the rest
                        Err(_) => pending.len(),                              // really invalid: lossy
                    };
                    let text = String::from_utf8_lossy(&pending[..valid]).into_owned();
                    pending.drain(..valid);
                    if text.is_empty() {
                        continue;
                    }
                    let _ = app.emit("program-output", OutEvent { id, stream, text });
                    if total.fetch_add(n, Ordering::SeqCst) + n > MAX_OUTPUT {
                        let _ = app.emit(
                            "program-output",
                            OutEvent { id, stream: "info", text: "\n… stopped: more than 1 MB of output (endless loop?)\n".into() },
                        );
                        killed.store(true, Ordering::SeqCst);
                        let _ = child.lock().unwrap().kill();
                        break;
                    }
                }
            })
        };
        let t_out = pump(Box::new(out), "stdout");
        let t_err = pump(Box::new(err), "stderr");

        {
            let (app, child, killed) = (app.clone(), child.clone(), killed.clone());
            std::thread::spawn(move || {
                let _ = t_out.join();
                let _ = t_err.join();
                let code = loop {
                    match child.lock().unwrap().try_wait() {
                        Ok(Some(st)) => break st.code(),
                        Ok(None) => {}
                        Err(_) => break None,
                    }
                    std::thread::sleep(Duration::from_millis(20));
                };
                let _ = app.emit("program-exit", ExitEvent { id, exit_code: code, killed: killed.load(Ordering::SeqCst) });
            });
        }

        *self.current.lock().unwrap() = Some(Running { id, child, stdin, killed });
        Ok(id)
    }

    /// Send text (usually a line ending in "\n") to the program's stdin.
    pub fn input(&self, id: u64, text: &str) -> Result<(), String> {
        let mut cur = self.current.lock().unwrap();
        match cur.as_mut() {
            Some(r) if r.id == id => match r.stdin.as_mut() {
                Some(stdin) => stdin.write_all(text.as_bytes()).and_then(|_| stdin.flush()).map_err(|e| e.to_string()),
                None => Err("input is closed".into()),
            },
            _ => Err("the program is not running".into()),
        }
    }

    /// Close stdin: the program's next read returns "end of input" (Ctrl+D / Ctrl+Z in a terminal).
    pub fn close_input(&self, id: u64) {
        if let Some(r) = self.current.lock().unwrap().as_mut().filter(|r| r.id == id) {
            r.stdin = None;
        }
    }
}

// ---------------------------------------------------------------- rust-analyzer

struct LspProc {
    child: Child,
    stdin: ChildStdin,
}

#[derive(Default)]
pub struct Lsp {
    proc: Arc<Mutex<Option<LspProc>>>,
}

/// The scratch crate rust-analyzer works on. The editor's text is sent to it in memory
/// (didOpen/didChange), so the file on disk only has to exist.
fn prepare_root(root: &Path) -> Result<(), String> {
    std::fs::create_dir_all(root.join("src")).map_err(|e| e.to_string())?;
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"task\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    )
    .map_err(|e| e.to_string())?;
    let lib = root.join("src").join("lib.rs");
    if !lib.exists() {
        std::fs::write(lib, "").map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Is the rust-analyzer component installed? (rustup's proxy exists even when it isn't.)
pub fn analyzer_available() -> bool {
    let mut cmd = runner::tool_command("rust-analyzer");
    cmd.arg("--version");
    matches!(runner::run_with_timeout(cmd, Duration::from_secs(20)), Ok(f) if f.exit_code == Some(0))
}

impl Lsp {
    /// Start rust-analyzer (once). Returns the scratch crate's directory.
    pub fn start(&self, app: AppHandle, root: &Path) -> Result<String, String> {
        let root_str = root.to_string_lossy().into_owned();
        if self.proc.lock().unwrap().is_some() {
            return Ok(root_str);
        }
        prepare_root(root)?; // the caller checked analyzer_available() first
        let mut child = runner::tool_command("rust-analyzer")
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("could not start rust-analyzer: {e}"))?;
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let mut stderr = child.stderr.take().unwrap();
        std::thread::spawn(move || {
            let mut sink = Vec::new();
            let _ = stderr.read_to_end(&mut sink); // drain, so it can never block on a full pipe
        });
        let slot = self.proc.clone();
        std::thread::spawn(move || {
            let mut r = BufReader::new(stdout);
            while let Some(msg) = read_frame(&mut r) {
                let _ = app.emit("lsp-message", msg);
            }
            *slot.lock().unwrap() = None;
            let _ = app.emit("lsp-exit", ());
        });
        *self.proc.lock().unwrap() = Some(LspProc { child, stdin });
        Ok(root_str)
    }

    pub fn send(&self, msg: &str) -> Result<(), String> {
        let mut p = self.proc.lock().unwrap();
        let p = p.as_mut().ok_or("rust-analyzer is not running")?;
        write!(p.stdin, "Content-Length: {}\r\n\r\n{}", msg.len(), msg)
            .and_then(|_| p.stdin.flush())
            .map_err(|e| e.to_string())
    }

    pub fn stop(&self) {
        if let Some(mut p) = self.proc.lock().unwrap().take() {
            let _ = p.child.kill();
        }
    }
}

/// One LSP message: `Content-Length: N\r\n\r\n` + N bytes of JSON.
fn read_frame(r: &mut impl BufRead) -> Option<String> {
    let mut len = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(v) = line.strip_prefix("Content-Length:") {
            len = v.trim().parse::<usize>().ok();
        }
    }
    let mut body = vec![0; len?];
    r.read_exact(&mut body).ok()?;
    String::from_utf8(body).ok()
}

/// `rustup component add rust-analyzer rust-src` (rust-src lets it complete `std` items).
pub fn install_analyzer() -> Result<String, String> {
    let mut cmd = runner::tool_command("rustup");
    cmd.args(["component", "add", "rust-analyzer", "rust-src"]);
    let f = runner::run_with_timeout(cmd, Duration::from_secs(600))?;
    if f.exit_code == Some(0) {
        Ok(f.stderr)
    } else {
        Err(format!("rustup failed:\n{}{}", f.stdout, f.stderr))
    }
}

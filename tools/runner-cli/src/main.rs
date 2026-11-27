//! `boti-runner <data_dir>` reads `{"task_id","lib_rs","tests_rs"}` JSON on stdin, runs the tests
//! and prints a RunResult as JSON. With `"mode":"run"` it builds lib_rs as a program and runs it; `"mode":"build"` only builds it
//! and returns the program path in `exe`. `boti-runner --version` prints the toolchain version.
//! Same code path as the desktop app: the runner module is shared, not copied.

#[path = "../../../src-tauri/src/runner.rs"]
mod runner;

use std::io::Read;

#[derive(serde::Deserialize)]
struct Req {
    task_id: String,
    lib_rs: String,
    #[serde(default)]
    tests_rs: String,
    #[serde(default)]
    mode: String,
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    if arg == "--version" {
        println!("{}", runner::toolchain_version());
        return;
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).expect("stdin");
    let out = serde_json::from_str::<Req>(&input)
        .map_err(|e| e.to_string())
        .and_then(|r| {
            let data = std::path::Path::new(&arg);
            if r.mode == "run" {
                runner::run_program(data, &r.task_id, &r.lib_rs)
            } else if r.mode == "build" {
                runner::build_program(data, &r.task_id, &r.lib_rs) // dev server starts `exe` itself
            } else {
                runner::run_task(data, &r.task_id, &r.lib_rs, &r.tests_rs)
            }
        });
    match out {
        Ok(res) => println!("{}", serde_json::to_string(&res).unwrap()),
        Err(e) => {
            println!("{}", serde_json::json!({ "error": e }));
            std::process::exit(1);
        }
    }
}

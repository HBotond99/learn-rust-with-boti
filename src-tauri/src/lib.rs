//! Learn Rust with Boti — backend.
//!
//! Responsibilities:
//! * persist learner state (progress, notes, code drafts) as JSON in the app data dir
//! * compile + test a task: write the learner's code into a throw-away cargo project,
//!   run `cargo test`, and turn the output into structured results for the UI.

mod interactive;
mod runner;

use std::fs;
use std::path::PathBuf;
use tauri::Manager;

fn data_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[tauri::command]
fn load_state(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let path = data_dir(&app)?.join("state.json");
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
        Err(_) => Ok(serde_json::Value::Null),
    }
}

#[tauri::command]
fn save_state(app: tauri::AppHandle, state: serde_json::Value) -> Result<(), String> {
    let dir = data_dir(&app)?;
    let tmp = dir.join("state.json.tmp");
    let text = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    // write-then-rename so a crash never leaves a half-written state file
    fs::rename(&tmp, dir.join("state.json")).map_err(|e| e.to_string())
}

#[tauri::command]
fn toolchain_version() -> String {
    runner::toolchain_version()
}

#[tauri::command]
async fn run_task(
    app: tauri::AppHandle,
    task_id: String,
    lib_rs: String,
    tests_rs: String,
) -> Result<runner::RunResult, String> {
    let dir = data_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || runner::run_task(&dir, &task_id, &lib_rs, &tests_rs))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn run_program(app: tauri::AppHandle, task_id: String, code: String) -> Result<runner::RunResult, String> {
    let dir = data_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || runner::run_program(&dir, &task_id, &code))
        .await
        .map_err(|e| e.to_string())?
}

/// Interactive "▶ Run": build, then start the program. Output arrives as `program-output` /
/// `program-exit` events; `run_id` in the result says which run they belong to.
#[tauri::command]
async fn start_program(
    app: tauri::AppHandle,
    programs: tauri::State<'_, interactive::Programs>,
    task_id: String,
    code: String,
    sliders: Option<std::collections::HashMap<String, f64>>,
) -> Result<runner::RunResult, String> {
    programs.stop(); // the old .exe must not be running while cargo replaces it
    let dir = data_dir(&app)?;
    let mut result = tauri::async_runtime::spawn_blocking(move || runner::build_program(&dir, &task_id, &code))
        .await
        .map_err(|e| e.to_string())??;
    if let Some(exe) = result.exe.take() {
        let mut cmd = runner::program_command(&exe);
        // slider positions from the Run panel, read by boti::slider() in the learner's program
        for (name, value) in sliders.unwrap_or_default() {
            cmd.env(runner::slider_env_key(&name), value.to_string());
        }
        result.run_id = Some(programs.start(app, cmd)?);
    }
    Ok(result)
}

#[tauri::command]
fn program_input(programs: tauri::State<'_, interactive::Programs>, id: u64, text: String) -> Result<(), String> {
    programs.input(id, &text)
}

#[tauri::command]
fn program_eof(programs: tauri::State<'_, interactive::Programs>, id: u64) {
    programs.close_input(id)
}

#[tauri::command]
fn program_stop(programs: tauri::State<'_, interactive::Programs>) {
    programs.stop()
}

/// Start rust-analyzer for editor autocomplete. Err starting with "missing:" = not installed.
#[tauri::command]
async fn lsp_start(app: tauri::AppHandle, lsp: tauri::State<'_, interactive::Lsp>) -> Result<String, String> {
    let root = data_dir(&app)?.join("lsp");
    let lsp = lsp.inner();
    // the availability check runs a process: keep it off the UI thread
    let ok = tauri::async_runtime::spawn_blocking(interactive::analyzer_available).await.map_err(|e| e.to_string())?;
    if !ok {
        return Err("missing: rust-analyzer is not installed".into());
    }
    lsp.start(app, &root)
}

#[tauri::command]
fn lsp_send(lsp: tauri::State<'_, interactive::Lsp>, msg: String) -> Result<(), String> {
    lsp.send(&msg)
}

#[tauri::command]
async fn lsp_install() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(interactive::install_analyzer).await.map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(interactive::Programs::default())
        .manage(interactive::Lsp::default())
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_state,
            toolchain_version,
            run_task,
            run_program,
            start_program,
            program_input,
            program_eof,
            program_stop,
            lsp_start,
            lsp_send,
            lsp_install
        ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app, event| {
            // don't leave the learner's program or rust-analyzer running after the window closes
            if let tauri::RunEvent::Exit = event {
                use tauri::Manager;
                app.state::<interactive::Programs>().stop();
                app.state::<interactive::Lsp>().stop();
            }
        });
}

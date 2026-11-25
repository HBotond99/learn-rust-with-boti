//! Learn Rust with Boti — backend.
//!
//! Responsibilities:
//! * persist learner state (progress, notes, code drafts) as JSON in the app data dir
//! * compile + test a task: write the learner's code into a throw-away cargo project,
//!   run `cargo test`, and turn the output into structured results for the UI.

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            load_state,
            save_state,
            toolchain_version,
            run_task,
            run_program
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

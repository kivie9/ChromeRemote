use tauri::State;

use crate::db::{AuthorSuggestion, Task, TaskUpsert};
use crate::scheduler::RunnerStatus;

use super::AppState;

#[tauri::command]
pub fn list_tasks(state: State<'_, AppState>) -> Result<Vec<Task>, String> {
    state.db.list_tasks().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_task(state: State<'_, AppState>, input: TaskUpsert) -> Result<i64, String> {
    state.db.upsert_task(&input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.db.delete_task(id).map_err(|e| e.to_string())?;
    let _ = state.scheduler.remove_queued(id);
    Ok(())
}

#[tauri::command]
pub fn run_task_now(state: State<'_, AppState>, task_id: i64) -> Result<(), String> {
    state.scheduler.enqueue(task_id)
}

#[tauri::command]
pub fn remove_queued_task(state: State<'_, AppState>, task_id: i64) -> bool {
    state.scheduler.remove_queued(task_id)
}

#[tauri::command]
pub fn clear_task_queue(state: State<'_, AppState>) -> usize {
    state.scheduler.clear_queue()
}

#[tauri::command]
pub fn stop_running_task(state: State<'_, AppState>) {
    state.scheduler.stop_current();
}

#[tauri::command]
pub fn get_runner_status(state: State<'_, AppState>) -> RunnerStatus {
    state.scheduler.get_status()
}

#[tauri::command]
pub fn list_author_suggestions(state: State<'_, AppState>) -> Result<Vec<AuthorSuggestion>, String> {
    state.db.list_author_suggestions().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_saved_author(state: State<'_, AppState>, name: String) -> Result<(), String> {
    state
        .db
        .delete_saved_author(&name)
        .map_err(|e| e.to_string())
}

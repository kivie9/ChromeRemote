use tauri::State;

use crate::constants::defaults;
use crate::db::ActivityLog;

use super::AppState;

#[tauri::command]
pub fn list_activity_logs(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<ActivityLog>, String> {
    state
        .db
        .list_activity_logs(limit.unwrap_or(defaults::ACTIVITY_LOGS_LIST_LIMIT))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_activity_logs(state: State<'_, AppState>) -> Result<(), String> {
    state
        .db
        .clear_activity_logs()
        .map_err(|e| e.to_string())
}

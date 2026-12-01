use tauri::{AppHandle, State};

use crate::constants::{date_range, defaults, post_status};
use crate::db::{DashboardSummary, ScrapedPost};
use crate::matcher::MatchOutcome;
use crate::services::posts::{self as post_service, BatchEvalResult, BatchReplyResult};

use super::AppState;

#[tauri::command]
pub fn get_dashboard_stats(
    state: State<'_, AppState>,
    date_range: Option<String>,
) -> Result<DashboardSummary, String> {
    let range = date_range.as_deref().unwrap_or(date_range::LAST_7D);
    state
        .db
        .get_dashboard_stats(range)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_posts(
    state: State<'_, AppState>,
    status_filter: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<ScrapedPost>, String> {
    let filter_ref = status_filter
        .as_deref()
        .filter(|s| !s.is_empty() && *s != post_status::ALL);
    state
        .db
        .list_posts(filter_ref, limit.unwrap_or(defaults::POSTS_LIST_LIMIT))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_posts(state: State<'_, AppState>) -> Result<(), String> {
    state.db.clear_posts().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_post(state: State<'_, AppState>, post_id: i64) -> Result<(), String> {
    state.db.delete_post(post_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_posts(state: State<'_, AppState>, post_ids: Vec<i64>) -> Result<usize, String> {
    state
        .db
        .delete_posts_by_ids(&post_ids)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn approve_post_reply(
    app: AppHandle,
    state: State<'_, AppState>,
    post_id: i64,
    reply_text: String,
    allow_replied: Option<bool>,
) -> Result<(), String> {
    let settings = state.load_settings()?;
    post_service::approve_post_reply(
        &app,
        &state.db,
        &state.scheduler,
        &settings,
        post_id,
        &reply_text,
        allow_replied.unwrap_or(false),
    )
    .await
}

#[tauri::command]
pub fn dismiss_post(state: State<'_, AppState>, post_id: i64) -> Result<(), String> {
    state
        .db
        .update_post_status(post_id, post_status::IGNORED, "", "Người dùng bỏ qua")
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn evaluate_new_posts(
    app: AppHandle,
    state: State<'_, AppState>,
    rule_id: Option<i64>,
    post_ids: Option<Vec<i64>>,
) -> Result<BatchEvalResult, String> {
    let settings = state.load_settings()?;
    post_service::evaluate_new_posts(&app, &state.db, &settings, rule_id, post_ids).await
}

#[tauri::command]
pub async fn evaluate_single_post(
    app: AppHandle,
    state: State<'_, AppState>,
    post_id: i64,
    rule_id: Option<i64>,
) -> Result<MatchOutcome, String> {
    let settings = state.load_settings()?;
    post_service::evaluate_single_post(&app, &state.db, &settings, post_id, rule_id).await
}

#[tauri::command]
pub async fn reply_task_posts(
    app: AppHandle,
    state: State<'_, AppState>,
    task_id: i64,
    post_ids: Option<Vec<i64>>,
    include_replied: Option<bool>,
) -> Result<BatchReplyResult, String> {
    let settings = state.load_settings()?;
    post_service::reply_task_posts(
        &app,
        &state.db,
        &state.scheduler,
        &settings,
        task_id,
        post_ids,
        include_replied.unwrap_or(false),
    )
    .await
}

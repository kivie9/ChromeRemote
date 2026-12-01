use std::path::PathBuf;
use tauri::State;

use crate::ai::{
    detect_installed_clis, fetch_ai_models as run_fetch_ai_models,
    test_ai_connection as run_ai_ping, AiProfile, DetectedCli,
};
use crate::db::{AppSettings, TelegramConfig};
use crate::profiles::{resolve_chrome_exe, ResolvedChrome};
use crate::services::telegram::{
    detect_chat_id as run_detect_telegram_chat_id,
    test_connection as run_test_telegram_connection, TelegramDetectedChat,
};

use super::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.load_settings()
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<(), String> {
    state.db.save_settings(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn detect_chrome(state: State<'_, AppState>) -> Result<Option<ResolvedChrome>, String> {
    let settings = state.load_settings()?;
    let profile_dir = PathBuf::from(settings.chrome_profile_dir);
    let override_path = settings.chrome_exe_override;
    tokio::task::spawn_blocking(move || resolve_chrome_exe(&profile_dir, Some(&override_path)))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_ai_connection(
    state: State<'_, AppState>,
    profile: AiProfile,
) -> Result<String, String> {
    let settings = state.load_settings()?;
    run_ai_ping(&profile, &settings.ai_prompts)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_ai_models(profile: AiProfile) -> Result<Vec<String>, String> {
    run_fetch_ai_models(&profile).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn detect_ai_clis() -> Result<Vec<DetectedCli>, String> {
    tokio::task::spawn_blocking(detect_installed_clis)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pick_directory(
    window: tauri::Window,
    initial_dir: Option<String>,
    title: Option<String>,
) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || {
        let mut dialog = rfd::FileDialog::new().set_parent(&window);
        if let Some(t) = title.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            dialog = dialog.set_title(t);
        }
        if let Some(raw) = initial_dir.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let path = PathBuf::from(raw);
            if path.is_dir() {
                dialog = dialog.set_directory(&path);
            } else if let Some(parent) = path.parent() {
                if parent.is_dir() {
                    dialog = dialog.set_directory(parent);
                }
            }
        }
        dialog
            .pick_folder()
            .map(|p| p.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_telegram_connection(config: TelegramConfig) -> Result<String, String> {
    run_test_telegram_connection(&config)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn detect_telegram_chat_id(bot_token: String) -> Result<TelegramDetectedChat, String> {
    run_detect_telegram_chat_id(&bot_token)
        .await
        .map_err(|e| e.to_string())
}

use std::path::Path;
use tauri::State;

use crate::constants::urls;
use crate::db::Account;
use crate::profiles::{launch_chrome_manual, read_profiles_csv, resolve_chrome_launch_context};

use super::AppState;

#[tauri::command]
pub fn sync_profiles_from_csv(state: State<'_, AppState>) -> Result<usize, String> {
    let settings = state.load_settings()?;
    let profiles =
        read_profiles_csv(Path::new(&settings.chrome_profile_dir)).map_err(|e| e.to_string())?;
    state.db.sync_profiles(&profiles).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_accounts(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    state.db.list_accounts().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_account_meta(
    state: State<'_, AppState>,
    id: i64,
    fb_name: String,
    note: String,
    enabled: bool,
) -> Result<(), String> {
    state
        .db
        .update_account_meta(id, &fb_name, &note, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reset_account_fb_uid(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state
        .db
        .update_account_fb_uid(id, "")
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_account_chrome(
    state: State<'_, AppState>,
    account_id: i64,
    url: Option<String>,
) -> Result<(), String> {
    if state.scheduler.get_status().is_running {
        return Err(
            "Đang có phiên tự động hoặc gửi bình luận sử dụng Chrome. Hãy đợi xong hoặc bấm Dừng trước khi mở Chrome thủ công."
                .to_string(),
        );
    }
    let settings = state.load_settings()?;
    let account = state
        .db
        .get_account(account_id)
        .map_err(|e| e.to_string())?;
    let launch_ctx = resolve_chrome_launch_context(&settings).map_err(|e| e.to_string())?;

    let target_url = url.unwrap_or_else(|| urls::FACEBOOK_HOME.to_string());
    launch_chrome_manual(
        &launch_ctx.chrome_exe,
        &launch_ctx.user_data_dir,
        &account.profile_dir,
        settings.debug_port,
        Some(&target_url),
    )
    .map_err(|e| e.to_string())
}

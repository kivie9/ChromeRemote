pub mod ai;
pub mod cdp;
pub mod commands;
pub mod constants;
pub mod db;
pub mod facebook;
pub mod matcher;
pub mod profiles;
pub mod schedule;
pub mod scheduler;
pub mod secrets;
pub mod services;
pub mod utils;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::menu::MenuItem;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

use commands::AppState;
use constants::paths;
use db::Database;
use profiles::{detect_workspace_root, read_profiles_csv};
use scheduler::SchedulerHandle;

/// Kiểm tra thư mục có quyền tạo và ghi file hay không (dùng để nhận biết chế độ portable).
fn is_dir_writable(dir: &std::path::Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".write_probe_{}", std::process::id()));
    if std::fs::File::create(&probe).is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Ưu tiên lưu DB cạnh workspace nếu chạy portable (có ChromeProfile và ghi được),
/// ngược lại dùng thư mục AppData chuẩn của hệ điều hành.
fn resolve_db_path(app: &tauri::App) -> std::path::PathBuf {
    let workspace = detect_workspace_root();
    let portable_data_dir = workspace.join(paths::APP_DIR).join(paths::DATA_DIR);
    if workspace.join(paths::CHROME_PROFILE_DIR).is_dir() && is_dir_writable(&portable_data_dir) {
        return portable_data_dir.join(paths::DB_FILE);
    }
    app.path()
        .app_data_dir()
        .map(|d| d.join(paths::DATA_DIR).join(paths::DB_FILE))
        .unwrap_or_else(|_| portable_data_dir.join(paths::DB_FILE))
}

fn focus_main_window(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            focus_main_window(app);
        }))
        .setup(|app| {
            let db_path = resolve_db_path(app);
            let db = Arc::new(Database::open(&db_path)?);

            // Tự động đồng bộ profiles.csv ngay khi mở app lần đầu (nếu tìm thấy)
            if let Ok(settings) = db.get_default_settings() {
                let profile_dir = std::path::Path::new(&settings.chrome_profile_dir);
                if let Ok(csv_profiles) = read_profiles_csv(profile_dir) {
                    let _ = db.sync_profiles(&csv_profiles);
                }
            }

            let scheduler = SchedulerHandle::start(app.handle().clone(), Arc::clone(&db));
            let quitting = Arc::new(AtomicBool::new(false));
            app.manage(AppState {
                db,
                scheduler,
                quitting,
            });

            let show_item = MenuItem::with_id(app, "show", "Mở Quản Lý Tài Khoản", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Thoát hẳn ứng dụng", true, None::<&str>)?;
            let tray_menu = tauri::menu::Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("Quản Lý Tài Khoản")
                .show_menu_on_left_click(false)
                .on_menu_event(|app_handle, event| match event.id().as_ref() {
                    "show" => focus_main_window(app_handle),
                    "quit" => {
                        if let Some(state) = app_handle.try_state::<AppState>() {
                            state.quitting.store(true, Ordering::Relaxed);
                        }
                        app_handle.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        focus_main_window(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app_handle = window.app_handle();
                if let Some(state) = app_handle.try_state::<AppState>() {
                    if state.quitting.load(Ordering::Relaxed) {
                        return;
                    }
                    let should_minimize = state
                        .db
                        .get_default_settings()
                        .map(|s| s.minimize_to_tray)
                        .unwrap_or(true);
                    if should_minimize {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::test_telegram_connection,
            commands::detect_telegram_chat_id,
            commands::detect_chrome,
            commands::pick_directory,
            commands::sync_profiles_from_csv,
            commands::list_accounts,
            commands::update_account_meta,
            commands::reset_account_fb_uid,
            commands::open_account_chrome,
            commands::list_rules,
            commands::upsert_rule,
            commands::delete_rule,
            commands::test_rule_match,
            commands::test_ai_connection,
            commands::fetch_ai_models,
            commands::detect_ai_clis,
            commands::list_tasks,
            commands::upsert_task,
            commands::delete_task,
            commands::run_task_now,
            commands::remove_queued_task,
            commands::clear_task_queue,
            commands::stop_running_task,
            commands::get_runner_status,
            commands::list_author_suggestions,
            commands::delete_saved_author,
            commands::list_posts,
            commands::get_dashboard_stats,
            commands::clear_posts,
            commands::delete_post,
            commands::delete_posts,
            commands::approve_post_reply,
            commands::dismiss_post,
            commands::evaluate_new_posts,
            commands::evaluate_single_post,
            commands::reply_task_posts,
            commands::list_activity_logs,
            commands::clear_activity_logs,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khi chạy ứng dụng Quản Lý Tài Khoản");
}

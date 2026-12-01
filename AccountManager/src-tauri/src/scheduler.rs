use chrono::{Local, Timelike};
use serde::Serialize;
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Notify;

use crate::commands::AppState;
use crate::constants::{events, log_level, task_mode, timings};
use crate::db::Database;
use crate::facebook::run_facebook_task;
use crate::services::posts as post_service;
use crate::services::telegram as telegram_service;
use crate::utils::{lock_unpoisoned, now_timestamp};

#[derive(Debug, Clone, Serialize)]
pub struct LogEvent {
    pub id: i64,
    pub timestamp: String,
    pub level: String, // "info" | "success" | "warn" | "error"
    pub task_id: Option<i64>,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunnerStatus {
    pub is_running: bool,
    pub active_task_id: Option<i64>,
    pub active_task_name: Option<String>,
    pub queued_task_ids: Vec<i64>,
}

struct SchedulerState {
    is_running: bool,
    active_task_id: Option<i64>,
    active_task_name: Option<String>,
    pending_queue: VecDeque<i64>,
}

impl SchedulerState {
    fn new() -> Self {
        Self {
            is_running: false,
            active_task_id: None,
            active_task_name: None,
            pending_queue: VecDeque::new(),
        }
    }

    fn snapshot(&self) -> RunnerStatus {
        RunnerStatus {
            is_running: self.is_running,
            active_task_id: self.active_task_id,
            active_task_name: self.active_task_name.clone(),
            queued_task_ids: self.pending_queue.iter().copied().collect(),
        }
    }

    fn enqueue(&mut self, task_id: i64) -> Result<RunnerStatus, String> {
        if self.active_task_id == Some(task_id) || self.pending_queue.contains(&task_id) {
            return Err("Nhiệm vụ này đang chạy hoặc đã nằm trong hàng đợi".to_string());
        }
        self.pending_queue.push_back(task_id);
        Ok(self.snapshot())
    }

    fn remove_queued(&mut self, task_id: i64) -> Option<RunnerStatus> {
        let pos = self.pending_queue.iter().position(|&id| id == task_id)?;
        self.pending_queue.remove(pos);
        Some(self.snapshot())
    }

    fn clear_queue(&mut self) -> (usize, RunnerStatus) {
        let len = self.pending_queue.len();
        self.pending_queue.clear();
        (len, self.snapshot())
    }

    fn mark_idle(&mut self) -> RunnerStatus {
        self.is_running = false;
        self.active_task_id = None;
        self.active_task_name = None;
        self.snapshot()
    }
}

pub struct SchedulerHandle {
    app: AppHandle,
    state: Arc<Mutex<SchedulerState>>,
    queue_notify: Arc<Notify>,
    cancel_flag: Arc<AtomicBool>,
    chrome_lock: Arc<tokio::sync::Mutex<()>>,
}

/// Guard giữ khóa Chrome độc quyền cho phiên thủ công và tự động trả trạng thái về rảnh khi drop.
pub struct ManualRunGuard {
    _lock: tokio::sync::OwnedMutexGuard<()>,
    cancel_flag: Arc<AtomicBool>,
    state: Arc<Mutex<SchedulerState>>,
    app: AppHandle,
}

impl ManualRunGuard {
    pub fn cancel_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancel_flag)
    }
}

impl Drop for ManualRunGuard {
    fn drop(&mut self) {
        let idle_snapshot = lock_unpoisoned(&self.state).mark_idle();
        let _ = self.app.emit(events::RUNNER_STATUS, idle_snapshot);
    }
}

impl SchedulerHandle {
    pub fn start(app: AppHandle, db: Arc<Database>) -> Self {
        let state = Arc::new(Mutex::new(SchedulerState::new()));
        let queue_notify = Arc::new(Notify::new());
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let chrome_lock = Arc::new(tokio::sync::Mutex::new(()));

        // Worker chạy tuần tự các nhiệm vụ trong hàng đợi
        let worker_db = Arc::clone(&db);
        let worker_app = app.clone();
        let worker_cancel = Arc::clone(&cancel_flag);
        let worker_state = Arc::clone(&state);
        let worker_notify = Arc::clone(&queue_notify);
        let worker_chrome_lock = Arc::clone(&chrome_lock);

        tauri::async_runtime::spawn(async move {
            loop {
                let has_pending = !lock_unpoisoned(&worker_state).pending_queue.is_empty();
                if !has_pending {
                    worker_notify.notified().await;
                    continue;
                }

                let _chrome_guard = worker_chrome_lock.lock().await;

                let task_id = {
                    let mut st = lock_unpoisoned(&worker_state);
                    let Some(id) = st.pending_queue.pop_front() else {
                        continue;
                    };
                    st.is_running = true;
                    st.active_task_id = Some(id);
                    st.active_task_name = None;
                    id
                };

                let task = match worker_db.get_task(task_id) {
                    Ok(t) => t,
                    Err(e) => {
                        let idle_snapshot = lock_unpoisoned(&worker_state).mark_idle();
                        let _ = worker_app.emit(events::RUNNER_STATUS, idle_snapshot);
                        emit_log(&worker_app, log_level::ERROR, Some(task_id), &e.to_string());
                        continue;
                    }
                };

                worker_cancel.store(false, Ordering::Relaxed);

                let running_snapshot = {
                    let mut st = lock_unpoisoned(&worker_state);
                    st.active_task_name = Some(task.name.clone());
                    st.snapshot()
                };
                let _ = worker_app.emit(events::RUNNER_STATUS, running_snapshot);
                let _ = worker_db.update_task_status(task.id, "Đang chạy...", false);
                emit_log(
                    &worker_app,
                    log_level::INFO,
                    Some(task.id),
                    &format!("Bắt đầu nhiệm vụ: {}", task.name),
                );

                let started_at = std::time::Instant::now();
                let result = async {
                    let settings = worker_db.get_default_settings()?;
                    let account = worker_db.get_account(task.account_id)?;
                    if !account.enabled {
                        anyhow::bail!(
                            "Tài khoản '{}' đang ở trạng thái Tạm tắt. Hãy bật lại ở mục Tài khoản nếu muốn chạy nhiệm vụ này.",
                            account.shortcut_name
                        );
                    }

                    let summary = run_facebook_task(
                        &worker_db,
                        &settings,
                        &task,
                        &account,
                        Arc::clone(&worker_cancel),
                        |level, msg| emit_log(&worker_app, level, Some(task.id), msg),
                    )
                    .await?;

                    Ok::<_, anyhow::Error>((settings, summary))
                }
                .await;

                match result {
                    Ok((settings, summary)) => {
                        let mut details = vec![
                            format!("quét {}", summary.scanned),
                            format!("trùng {}", summary.skipped_seen),
                        ];
                        if summary.skipped_too_old > 0 {
                            details.push(format!("quá hạn {}", summary.skipped_too_old));
                        }
                        if summary.skipped_author > 0 {
                            details.push(format!("lọc tác giả {}", summary.skipped_author));
                        }

                        let mut status_text = format!(
                            "Đã lưu {} bài mới ({})",
                            summary.saved_new,
                            details.join(", ")
                        );
                        let mut eval_result: Option<post_service::BatchEvalResult> = None;
                        let mut eval_error: Option<String> = None;
                        let mut reply_result: Option<post_service::BatchReplyResult> = None;
                        let mut reply_error: Option<String> = None;

                        if !summary.saved_post_ids.is_empty()
                            && !worker_cancel.load(Ordering::Relaxed)
                        {
                            let _ = worker_app.emit(events::DATA_UPDATED, ());
                            let _ = worker_db.update_task_status(
                                task.id,
                                &format!(
                                    "Đã lưu {} bài mới → đang chấm AI...",
                                    summary.saved_new
                                ),
                                false,
                            );

                            match post_service::evaluate_new_posts_cancellable(
                                &worker_app,
                                &worker_db,
                                &settings,
                                Some(task.rule_id),
                                Some(summary.saved_post_ids.clone()),
                                Some(Arc::clone(&worker_cancel)),
                            )
                            .await
                            {
                                Ok(eval_res) => {
                                    let err_suffix = if eval_res.errors > 0 {
                                        format!(", lỗi {}", eval_res.errors)
                                    } else {
                                        String::new()
                                    };
                                    status_text = format!(
                                        "{} · AI: khớp {}, bỏ qua {}{}",
                                        status_text,
                                        eval_res.matched,
                                        eval_res.ignored,
                                        err_suffix
                                    );
                                    let matched_count = eval_res.matched;
                                    eval_result = Some(eval_res);

                                    if task.mode == task_mode::AUTO_REPLY
                                        && matched_count > 0
                                        && !worker_cancel.load(Ordering::Relaxed)
                                    {
                                        let _ = worker_db.update_task_status(
                                            task.id,
                                            &format!(
                                                "AI khớp {} bài → đang tự động trả lời...",
                                                matched_count
                                            ),
                                            false,
                                        );
                                        match post_service::reply_task_posts_cancellable(
                                            &worker_app,
                                            &worker_db,
                                            &settings,
                                            task.id,
                                            Some(summary.saved_post_ids.clone()),
                                            false,
                                            Some(Arc::clone(&worker_cancel)),
                                        )
                                        .await
                                        {
                                            Ok(reply_res) => {
                                                let fail_suffix = if reply_res.failed > 0 {
                                                    format!(", lỗi {}", reply_res.failed)
                                                } else {
                                                    String::new()
                                                };
                                                status_text = format!(
                                                    "{} · Đã gửi {}/{}{}",
                                                    status_text,
                                                    reply_res.sent,
                                                    reply_res.total,
                                                    fail_suffix
                                                );
                                                reply_result = Some(reply_res);
                                            }
                                            Err(reply_err) => {
                                                emit_log(
                                                    &worker_app,
                                                    log_level::ERROR,
                                                    Some(task.id),
                                                    &format!(
                                                        "Lỗi tự động trả lời sau khi quét: {}",
                                                        reply_err
                                                    ),
                                                );
                                                reply_error = Some(reply_err);
                                            }
                                        }
                                    }
                                }
                                Err(eval_err) => {
                                    emit_log(
                                        &worker_app,
                                        log_level::ERROR,
                                        Some(task.id),
                                        &format!("Lỗi chấm AI sau khi quét: {}", eval_err),
                                    );
                                    eval_error = Some(eval_err);
                                }
                            }
                        }

                        let _ = worker_db.update_task_status(task.id, &status_text, true);
                        emit_log(&worker_app, log_level::SUCCESS, Some(task.id), &status_text);

                        let report = telegram_service::TaskCompletionReport {
                            task_id: task.id,
                            task_name: task.name.clone(),
                            account_name: task.account_name.clone(),
                            rule_name: task.rule_name.clone(),
                            task_mode: task.mode.clone(),
                            duration_secs: started_at.elapsed().as_secs(),
                            was_cancelled: worker_cancel.load(Ordering::Relaxed),
                            scan: Some(summary),
                            eval: eval_result,
                            eval_error,
                            reply: reply_result,
                            reply_error,
                            fatal_error: None,
                        };
                        let tg_app = worker_app.clone();
                        let tg_cfg = worker_db
                            .get_default_settings()
                            .map(|s| s.telegram)
                            .unwrap_or(settings.telegram);
                        tauri::async_runtime::spawn(async move {
                            telegram_service::notify_task_completion(&tg_app, &tg_cfg, &report).await;
                        });
                    }
                    Err(err) => {
                        let err_str = err.to_string();
                        let msg = format!("Lỗi: {}", err_str);
                        let _ = worker_db.update_task_status(task.id, &msg, true);
                        emit_log(&worker_app, log_level::ERROR, Some(task.id), &msg);

                        if let Ok(latest_settings) = worker_db.get_default_settings() {
                            let report = telegram_service::TaskCompletionReport {
                                task_id: task.id,
                                task_name: task.name.clone(),
                                account_name: task.account_name.clone(),
                                rule_name: task.rule_name.clone(),
                                task_mode: task.mode.clone(),
                                duration_secs: started_at.elapsed().as_secs(),
                                was_cancelled: worker_cancel.load(Ordering::Relaxed),
                                scan: None,
                                eval: None,
                                eval_error: None,
                                reply: None,
                                reply_error: None,
                                fatal_error: Some(err_str),
                            };
                            let tg_app = worker_app.clone();
                            let tg_cfg = latest_settings.telegram;
                            tauri::async_runtime::spawn(async move {
                                telegram_service::notify_task_completion(&tg_app, &tg_cfg, &report)
                                    .await;
                            });
                        }
                    }
                }

                let idle_snapshot = lock_unpoisoned(&worker_state).mark_idle();
                let _ = worker_app.emit(events::RUNNER_STATUS, idle_snapshot);
                let _ = worker_app.emit(events::DATA_UPDATED, ());
            }
        });

        // Vòng lặp kiểm tra lịch chạy tự động định kỳ (hỗ trợ chạy bù nếu máy vừa Sleep qua mốc hẹn)
        let cron_db = Arc::clone(&db);
        let cron_app = app.clone();
        let cron_state = Arc::clone(&state);
        let cron_notify = Arc::clone(&queue_notify);
        tauri::async_runtime::spawn(async move {
            let mut triggered_keys: HashSet<String> = HashSet::new();
            let mut last_check = Local::now() - chrono::Duration::minutes(1);
            let mut current_day = Local::now().format("%Y-%m-%d").to_string();

            loop {
                tokio::time::sleep(Duration::from_secs(timings::SCHEDULER_POLL_INTERVAL_SECS)).await;
                let now = Local::now();
                let day = now.format("%Y-%m-%d").to_string();

                if day != current_day {
                    let yesterday = (now - chrono::Duration::days(1))
                        .format("%Y-%m-%d")
                        .to_string();
                    triggered_keys.retain(|k| k.starts_with(&day) || k.starts_with(&yesterday));
                    current_day = day.clone();
                }

                if let Ok(tasks) = cron_db.list_tasks() {
                    for task in tasks {
                        if !task.schedule_enabled {
                            continue;
                        }
                        if let Some((slot_day, hm, is_catchup)) = find_due_schedule_slot(
                            &task.schedule_time,
                            last_check,
                            now,
                            timings::SCHEDULER_CATCHUP_MAX_MINS,
                        ) {
                            let key = format!("{}:{}:{}", slot_day, task.id, hm);
                            if triggered_keys.insert(key) {
                                let enqueue_res = lock_unpoisoned(&cron_state).enqueue(task.id);
                                if let Ok(snapshot) = enqueue_res {
                                    cron_notify.notify_one();
                                    let _ = cron_app.emit(events::RUNNER_STATUS, snapshot);
                                    let msg = if is_catchup {
                                        format!(
                                            "Chạy bù lịch hẹn ({}) → đưa '{}' vào hàng đợi",
                                            hm, task.name
                                        )
                                    } else {
                                        format!(
                                            "Đến giờ hẹn ({}) → đưa '{}' vào hàng đợi",
                                            hm, task.name
                                        )
                                    };
                                    emit_log(&cron_app, log_level::INFO, Some(task.id), &msg);
                                }
                            }
                        }
                    }
                }
                last_check = now;
            }
        });

        Self {
            app,
            state,
            queue_notify,
            cancel_flag,
            chrome_lock,
        }
    }

    /// Chiếm khóa Chrome độc quyền cho thao tác thủ công (gửi bình luận đơn lẻ/hàng loạt).
    pub fn try_acquire_manual_session(
        &self,
        app: &AppHandle,
        task_id: Option<i64>,
        label: &str,
    ) -> Result<ManualRunGuard, String> {
        let lock = Arc::clone(&self.chrome_lock)
            .try_lock_owned()
            .map_err(|_| {
                "Đang có phiên Chrome khác hoạt động. Vui lòng đợi hoàn tất hoặc bấm Dừng."
                    .to_string()
            })?;
        self.cancel_flag.store(false, Ordering::Relaxed);
        let running_snapshot = {
            let mut st = lock_unpoisoned(&self.state);
            st.is_running = true;
            st.active_task_id = task_id;
            st.active_task_name = Some(label.to_string());
            st.snapshot()
        };
        let _ = app.emit(events::RUNNER_STATUS, running_snapshot);
        Ok(ManualRunGuard {
            _lock: lock,
            cancel_flag: Arc::clone(&self.cancel_flag),
            state: Arc::clone(&self.state),
            app: app.clone(),
        })
    }

    pub fn enqueue(&self, task_id: i64) -> Result<(), String> {
        let snapshot = lock_unpoisoned(&self.state).enqueue(task_id)?;
        self.queue_notify.notify_one();
        let _ = self.app.emit(events::RUNNER_STATUS, snapshot);
        Ok(())
    }

    pub fn remove_queued(&self, task_id: i64) -> bool {
        let removed = lock_unpoisoned(&self.state).remove_queued(task_id);
        if let Some(snapshot) = removed {
            let _ = self.app.emit(events::RUNNER_STATUS, snapshot);
            emit_log(
                &self.app,
                log_level::INFO,
                Some(task_id),
                "Đã bỏ nhiệm vụ khỏi hàng đợi",
            );
            true
        } else {
            false
        }
    }

    pub fn clear_queue(&self) -> usize {
        let (count, snapshot) = lock_unpoisoned(&self.state).clear_queue();
        if count > 0 {
            let _ = self.app.emit(events::RUNNER_STATUS, snapshot);
            emit_log(
                &self.app,
                log_level::INFO,
                None,
                &format!("Đã xóa {} nhiệm vụ khỏi hàng đợi", count),
            );
        }
        count
    }

    pub fn stop_current(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    pub fn get_status(&self) -> RunnerStatus {
        lock_unpoisoned(&self.state).snapshot()
    }
}

pub fn emit_log(app: &AppHandle, level: &str, task_id: Option<i64>, message: &str) {
    let timestamp = Local::now().format("%H:%M:%S").to_string();
    let persisted = app
        .try_state::<AppState>()
        .and_then(|state| state.db.insert_activity_log(&timestamp, level, task_id, message).ok());

    let ev = match persisted {
        Some(row) => LogEvent {
            id: row.id,
            timestamp: row.timestamp,
            level: row.level,
            task_id: row.task_id,
            message: row.message,
            created_at: row.created_at,
        },
        None => LogEvent {
            id: 0,
            timestamp,
            level: level.to_string(),
            task_id,
            message: message.to_string(),
            created_at: now_timestamp(),
        },
    };
    let _ = app.emit(events::TASK_LOG, ev);
}

fn truncate_to_minute(dt: chrono::DateTime<Local>) -> chrono::DateTime<Local> {
    dt.with_second(0)
        .and_then(|d| d.with_nanosecond(0))
        .unwrap_or(dt)
}

/// Tìm mốc lịch hẹn gần nhất nằm trong khoảng `(last_check, now]` và không quá `max_catchup_mins` phút.
/// Trả về `(date_key, hhmm, is_catchup)` để hỗ trợ chạy bù khi máy vừa Sleep qua giờ hẹn.
pub fn find_due_schedule_slot(
    schedule_expr: &str,
    last_check: chrono::DateTime<Local>,
    now: chrono::DateTime<Local>,
    max_catchup_mins: i64,
) -> Option<(String, String, bool)> {
    let last_min = truncate_to_minute(last_check);
    let now_min = truncate_to_minute(now);
    if now_min <= last_min {
        return None;
    }

    let next_unseen = last_min + chrono::Duration::minutes(1);
    let catchup_floor = now_min - chrono::Duration::minutes(max_catchup_mins.max(0));
    let earliest_min = if next_unseen > catchup_floor {
        next_unseen
    } else {
        catchup_floor
    };
    if earliest_min > now_min {
        return None;
    }

    let mut cur = now_min;
    while cur >= earliest_min {
        if crate::schedule::schedule_matches_datetime(schedule_expr, &cur) {
            let delay_mins = (now_min - cur).num_minutes();
            return Some((
                cur.format("%Y-%m-%d").to_string(),
                cur.format("%H:%M").to_string(),
                delay_mins >= timings::SCHEDULER_CATCHUP_LABEL_MIN_MINS,
            ));
        }
        cur -= chrono::Duration::minutes(1);
    }
    None
}

/// Phân tách chuỗi giờ chạy (hỗ trợ 1 hoặc nhiều mốc `HH:MM` cách nhau bằng dấu phẩy / chấm phẩy / khoảng trắng).
pub fn parse_schedule_times(raw: &str) -> Vec<String> {
    crate::schedule::parse_fixed_schedule_times(raw)
}

#[cfg(test)]
mod tests {
    use super::{find_due_schedule_slot, parse_schedule_times, SchedulerState};
    use chrono::{Local, TimeZone};

    fn local_dt(y: i32, m: u32, d: u32, h: u32, min: u32, sec: u32) -> chrono::DateTime<Local> {
        Local
            .with_ymd_and_hms(y, m, d, h, min, sec)
            .single()
            .expect("valid local datetime")
    }

    #[test]
    fn test_parse_schedule_times_multi_and_dedup() {
        assert_eq!(parse_schedule_times("08:30"), vec!["08:30"]);
        assert_eq!(
            parse_schedule_times("8:30, 12:30; 17:30, 08:30, 25:99, invalid"),
            vec!["08:30", "12:30", "17:30"]
        );
        assert!(parse_schedule_times("").is_empty());
    }

    #[test]
    fn test_find_due_schedule_slot_normal_and_catchup() {
        // Khớp đúng phút vừa bước qua -> is_catchup = false
        let last = local_dt(2026, 12, 1, 8, 29, 45);
        let now = local_dt(2026, 12, 1, 8, 30, 5);
        assert_eq!(
            find_due_schedule_slot("08:30", last, now, 60),
            Some(("2026-12-01".to_string(), "08:30".to_string(), false))
        );

        // Tick tiếp theo trong cùng phút -> None (không lặp)
        let now2 = local_dt(2026, 12, 1, 8, 30, 25);
        assert_eq!(find_due_schedule_slot("08:30", now, now2, 60), None);

        // Ngủ máy từ 08:20 -> 08:50 -> chạy bù mốc 08:30 với is_catchup = true
        let sleep_start = local_dt(2026, 12, 1, 8, 20, 0);
        let wake_up = local_dt(2026, 12, 1, 8, 50, 0);
        assert_eq!(
            find_due_schedule_slot("08:30", sleep_start, wake_up, 60),
            Some(("2026-12-01".to_string(), "08:30".to_string(), true))
        );

        // Ngủ quá 60 phút (08:30 -> 09:45) -> bỏ qua
        let late_wake = local_dt(2026, 12, 1, 9, 45, 0);
        assert_eq!(find_due_schedule_slot("08:30", sleep_start, late_wake, 60), None);

        // Qua nửa đêm: hẹn 23:55 hôm qua, wake lúc 00:10 hôm nay -> trả về date_key hôm qua
        let pre_mid = local_dt(2026, 12, 1, 23, 50, 0);
        let post_mid = local_dt(2026, 12, 2, 0, 10, 0);
        assert_eq!(
            find_due_schedule_slot("23:55", pre_mid, post_mid, 60),
            Some(("2026-12-01".to_string(), "23:55".to_string(), true))
        );

        // Lịch định kỳ every:15 sau khi sleep -> chỉ chọn mốc gần nhất (08:45)
        assert_eq!(
            find_due_schedule_slot("every:15@08:00-18:00", sleep_start, wake_up, 60),
            Some(("2026-12-01".to_string(), "08:45".to_string(), true))
        );
    }

    #[test]
    fn test_scheduler_state_queue_fifo_dedup_and_remove() {
        let mut st = SchedulerState::new();
        assert!(!st.snapshot().is_running);
        assert!(st.snapshot().queued_task_ids.is_empty());

        let snap1 = st.enqueue(10).expect("enqueue 10");
        assert_eq!(snap1.queued_task_ids, vec![10]);

        let snap2 = st.enqueue(20).expect("enqueue 20");
        assert_eq!(snap2.queued_task_ids, vec![10, 20]);

        let snap3 = st.enqueue(30).expect("enqueue 30");
        assert_eq!(snap3.queued_task_ids, vec![10, 20, 30]);

        // Trùng task đang nằm trong hàng đợi
        assert!(st.enqueue(20).is_err());

        // Bỏ giữa hàng đợi
        let after_remove = st.remove_queued(20).expect("remove 20");
        assert_eq!(after_remove.queued_task_ids, vec![10, 30]);
        assert!(st.remove_queued(99).is_none());

        // Giả lập pop chạy task 10
        let active_id = st.pending_queue.pop_front().unwrap();
        st.is_running = true;
        st.active_task_id = Some(active_id);
        st.active_task_name = Some("Task 10".to_string());
        assert!(st.enqueue(10).is_err());
        assert_eq!(st.snapshot().queued_task_ids, vec![30]);

        // mark_idle phải giữ nguyên pending_queue đang chờ
        let idle = st.mark_idle();
        assert!(!idle.is_running);
        assert_eq!(idle.active_task_id, None);
        assert_eq!(idle.queued_task_ids, vec![30]);

        // clear_queue
        st.enqueue(40).expect("enqueue 40");
        let (cleared, empty_snap) = st.clear_queue();
        assert_eq!(cleared, 2);
        assert!(empty_snap.queued_task_ids.is_empty());
    }
}

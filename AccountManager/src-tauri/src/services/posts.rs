//! Lớp dịch vụ nghiệp vụ cho bài viết: duyệt bình luận, đánh giá AI đơn lẻ và hàng loạt.

use rand::Rng;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

use crate::constants::{defaults, events, log_level, post_status};
use crate::db::{Account, AppSettings, Database, Rule, ScrapedPost};
use crate::facebook::{
    approve_and_send_comment, evaluate_saved_post, is_facebook_auth_error, open_comment_session,
    send_comment_on_session,
};
use crate::matcher::MatchOutcome;
use crate::scheduler::{emit_log, SchedulerHandle};

#[derive(Debug, Clone, serde::Serialize)]
pub struct BatchEvalResult {
    pub evaluated: usize,
    pub matched: usize,
    pub ignored: usize,
    pub errors: usize,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BatchReplyResult {
    pub total: usize,
    pub sent: usize,
    pub failed: usize,
}

fn random_reply_delay(min_sec: i32, max_sec: i32) -> Duration {
    let lo = min_sec.max(1) as u64;
    let hi = max_sec.max(lo as i32) as u64;
    let secs = if lo == hi {
        lo
    } else {
        rand::thread_rng().gen_range(lo..=hi)
    };
    Duration::from_secs(secs)
}

fn persist_post_evaluation(
    db: &Database,
    post_id: i64,
    rule_id: i64,
    outcome: &MatchOutcome,
) -> Result<(), String> {
    if outcome.matched {
        let reply = outcome.sample_reply.as_deref().unwrap_or("");
        db.update_post_evaluation(
            post_id,
            Some(rule_id),
            &outcome.reason,
            post_status::PENDING_APPROVAL,
            reply,
        )
        .map_err(|e| e.to_string())
    } else {
        db.update_post_evaluation(post_id, None, &outcome.reason, post_status::IGNORED, "")
            .map_err(|e| e.to_string())
    }
}

/// Kiểm tra tài khoản đang bật và đọc bộ đếm bình luận trong ngày trước khi gửi.
fn validate_reply_preconditions(
    db: &Database,
    account: &Account,
    max_replies_per_day: i32,
) -> Result<(Option<i64>, i64), String> {
    if !account.enabled {
        return Err(format!(
            "Tài khoản '{}' đang ở trạng thái Tạm tắt. Hãy bật lại ở mục Tài khoản trước khi gửi bình luận.",
            account.shortcut_name
        ));
    }
    let daily_limit = if max_replies_per_day > 0 {
        Some(max_replies_per_day as i64)
    } else {
        None
    };
    let replied_today = db
        .count_account_replies_today(account.id)
        .map_err(|e| e.to_string())?;
    Ok((daily_limit, replied_today))
}

pub async fn approve_post_reply(
    app: &AppHandle,
    db: &Database,
    scheduler: &SchedulerHandle,
    settings: &AppSettings,
    post_id: i64,
    reply_text: &str,
    allow_replied: bool,
) -> Result<(), String> {
    let post = db.get_post(post_id).map_err(|e| e.to_string())?;
    if post.status == post_status::REPLIED && !allow_replied {
        return Err(
            "Bài viết này đã được bình luận trước đó. Hãy dùng nút 'Trả lời lại' nếu muốn gửi thêm."
                .to_string(),
        );
    }

    let account = db
        .get_account(post.account_id)
        .map_err(|e| e.to_string())?;
    let task = db.get_task(post.task_id).ok();
    let like_before_comment = task.as_ref().map(|t| t.like_before_comment).unwrap_or(true);
    let max_replies_per_day = task.as_ref().map(|t| t.max_replies_per_day).unwrap_or(0);

    let (daily_limit, replied_today) =
        validate_reply_preconditions(db, &account, max_replies_per_day)?;
    if let Some(limit) = daily_limit {
        if replied_today >= limit {
            return Err(format!(
                "Tài khoản '{}' đã đạt giới hạn {}/{} bình luận hôm nay.",
                account.shortcut_name, replied_today, limit
            ));
        }
    }

    let _guard = scheduler.try_acquire_manual_session(
        app,
        Some(post.task_id),
        &format!("Gửi bình luận ({})", account.shortcut_name),
    )?;

    emit_log(
        app,
        log_level::INFO,
        Some(post.task_id),
        &format!(
            "Đang gửi bình luận đã duyệt bằng '{}'...",
            account.shortcut_name
        ),
    );

    match approve_and_send_comment(
        db,
        settings,
        &account,
        &post.post_url,
        reply_text,
        like_before_comment,
        allow_replied,
    )
    .await
    {
        Ok(()) => {
            db.update_post_status(post_id, post_status::REPLIED, reply_text, "")
                .map_err(|e| e.to_string())?;
            emit_log(
                app,
                log_level::SUCCESS,
                Some(post.task_id),
                "Đã gửi bình luận thành công!",
            );
            let _ = app.emit(events::DATA_UPDATED, ());
            Ok(())
        }
        Err(err) => {
            let err_str = err.to_string();
            let _ = db.update_post_status(post_id, post_status::FAILED, reply_text, &err_str);
            emit_log(app, log_level::ERROR, Some(post.task_id), &err_str);
            let _ = app.emit(events::DATA_UPDATED, ());
            Err(err_str)
        }
    }
}

pub async fn evaluate_new_posts(
    app: &AppHandle,
    db: &Database,
    settings: &AppSettings,
    rule_id: Option<i64>,
    post_ids: Option<Vec<i64>>,
) -> Result<BatchEvalResult, String> {
    evaluate_new_posts_cancellable(app, db, settings, rule_id, post_ids, None).await
}

pub async fn evaluate_new_posts_cancellable(
    app: &AppHandle,
    db: &Database,
    settings: &AppSettings,
    rule_id: Option<i64>,
    post_ids: Option<Vec<i64>>,
    cancel_flag: Option<Arc<AtomicBool>>,
) -> Result<BatchEvalResult, String> {
    let posts: Vec<ScrapedPost> = match post_ids {
        Some(ids) if !ids.is_empty() => db
            .list_posts_by_ids(&ids)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|p| p.status == post_status::NEW)
            .collect(),
        _ => db
            .list_posts(Some(post_status::NEW), defaults::POSTS_BATCH_EVAL_LIMIT)
            .map_err(|e| e.to_string())?,
    };

    let mut res = BatchEvalResult {
        evaluated: 0,
        matched: 0,
        ignored: 0,
        errors: 0,
    };

    if posts.is_empty() {
        return Ok(res);
    }

    // Nạp sẵn bảng tra cứu task -> rule_id và rule_id -> Rule một lần để tránh N+1 queries
    let task_rule_map: HashMap<i64, i64> = db
        .list_tasks()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|t| (t.id, t.rule_id))
        .collect();
    let rule_map: HashMap<i64, Rule> = db
        .list_rules()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|r| (r.id, r))
        .collect();

    emit_log(
        app,
        log_level::INFO,
        None,
        &format!("Bắt đầu kiểm tra {} bài viết mới bằng AI...", posts.len()),
    );

    for post in posts {
        if cancel_flag
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            emit_log(
                app,
                log_level::WARN,
                Some(post.task_id),
                "Đã dừng đánh giá AI theo yêu cầu.",
            );
            break;
        }
        let target_rule_id = match rule_id {
            Some(id) => id,
            None => match task_rule_map.get(&post.task_id) {
                Some(&rid) => rid,
                None => continue,
            },
        };
        let Some(rule) = rule_map.get(&target_rule_id) else {
            res.errors += 1;
            emit_log(
                app,
                log_level::ERROR,
                Some(post.task_id),
                &format!("Không tìm thấy quy tắc ID {}", target_rule_id),
            );
            continue;
        };

        res.evaluated += 1;
        match evaluate_saved_post(settings, &post, rule).await {
            Ok(outcome) => {
                if let Err(e) = persist_post_evaluation(db, post.id, rule.id, &outcome) {
                    res.errors += 1;
                    emit_log(
                        app,
                        log_level::ERROR,
                        Some(post.task_id),
                        &format!("Lỗi lưu kết quả bài #{}: {}", post.id, e),
                    );
                    continue;
                }
                if outcome.matched {
                    res.matched += 1;
                    emit_log(
                        app,
                        log_level::SUCCESS,
                        Some(post.task_id),
                        &format!("KHỚP bài của '{}': {}", post.author, outcome.reason),
                    );
                } else {
                    res.ignored += 1;
                }
                let _ = app.emit(events::DATA_UPDATED, ());
            }
            Err(err) => {
                res.errors += 1;
                emit_log(
                    app,
                    log_level::ERROR,
                    Some(post.task_id),
                    &format!("Lỗi AI bài #{}: {}", post.id, err),
                );
            }
        }
    }

    emit_log(
        app,
        log_level::INFO,
        None,
        &format!(
            "Hoàn tất đánh giá AI: {} bài (khớp {}, bỏ qua {}, lỗi {})",
            res.evaluated, res.matched, res.ignored, res.errors
        ),
    );
    let _ = app.emit(events::DATA_UPDATED, ());
    Ok(res)
}

pub async fn evaluate_single_post(
    app: &AppHandle,
    db: &Database,
    settings: &AppSettings,
    post_id: i64,
    rule_id: Option<i64>,
) -> Result<MatchOutcome, String> {
    let post = db.get_post(post_id).map_err(|e| e.to_string())?;
    let target_rule_id = match rule_id {
        Some(id) => id,
        None => db
            .get_task(post.task_id)
            .map_err(|e| e.to_string())?
            .rule_id,
    };
    let rule = db
        .get_rule(target_rule_id)
        .map_err(|e| e.to_string())?;

    let outcome = evaluate_saved_post(settings, &post, &rule)
        .await
        .map_err(|e| e.to_string())?;

    persist_post_evaluation(db, post.id, rule.id, &outcome)?;
    let _ = app.emit(events::DATA_UPDATED, ());
    Ok(outcome)
}

pub async fn reply_task_posts(
    app: &AppHandle,
    db: &Database,
    scheduler: &SchedulerHandle,
    settings: &AppSettings,
    task_id: i64,
    post_ids: Option<Vec<i64>>,
    include_replied: bool,
) -> Result<BatchReplyResult, String> {
    let task_name = db
        .get_task(task_id)
        .map(|t| t.name)
        .unwrap_or_else(|_| format!("Nhiệm vụ #{}", task_id));
    let guard = scheduler.try_acquire_manual_session(
        app,
        Some(task_id),
        &format!("Gửi bình luận: {}", task_name),
    )?;
    reply_task_posts_cancellable(
        app,
        db,
        settings,
        task_id,
        post_ids,
        include_replied,
        Some(guard.cancel_flag()),
    )
    .await
}

pub async fn reply_task_posts_cancellable(
    app: &AppHandle,
    db: &Database,
    settings: &AppSettings,
    task_id: i64,
    post_ids: Option<Vec<i64>>,
    include_replied: bool,
    cancel_flag: Option<Arc<AtomicBool>>,
) -> Result<BatchReplyResult, String> {
    let task = db.get_task(task_id).map_err(|e| e.to_string())?;
    let mut posts: Vec<ScrapedPost> = match post_ids {
        Some(ids) if !ids.is_empty() => db
            .list_posts_by_ids(&ids)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|p| {
                let status_ok = p.status == post_status::PENDING_APPROVAL
                    || p.status == post_status::FAILED
                    || (include_replied && p.status == post_status::REPLIED);
                p.task_id == task_id
                    && status_ok
                    && !p.reply_text.trim().is_empty()
                    && !p.post_url.trim().is_empty()
            })
            .collect(),
        _ => db
            .list_replyable_posts_by_task(task_id)
            .map_err(|e| e.to_string())?,
    };
    posts.sort_by_key(|p| p.id);

    let mut res = BatchReplyResult {
        total: posts.len(),
        sent: 0,
        failed: 0,
    };
    if posts.is_empty() {
        return Ok(res);
    }

    let account = db.get_account(task.account_id).map_err(|e| e.to_string())?;
    let (daily_limit, mut replied_today) =
        match validate_reply_preconditions(db, &account, task.max_replies_per_day) {
            Ok(v) => v,
            Err(msg) => {
                if !account.enabled {
                    emit_log(app, log_level::WARN, Some(task_id), &msg);
                }
                return Err(msg);
            }
        };

    if let Some(limit) = daily_limit {
        if replied_today >= limit {
            emit_log(
                app,
                log_level::WARN,
                Some(task_id),
                &format!(
                    "Tài khoản '{}' đã đạt giới hạn {}/{} bình luận hôm nay → bỏ qua đợt gửi của '{}'.",
                    account.shortcut_name, replied_today, limit, task.name
                ),
            );
            return Ok(res);
        }
    }

    emit_log(
        app,
        log_level::INFO,
        Some(task_id),
        &format!(
            "Bắt đầu gửi bình luận cho {} bài viết đủ điều kiện của '{}' (dùng chung 1 trình duyệt)...",
            posts.len(),
            task.name
        ),
    );

    let mut session = open_comment_session(settings, &account, &posts[0].post_url)
        .await
        .map_err(|e| e.to_string())?;

    let mut auth_abort_err: Option<String> = None;

    for (idx, post) in posts.iter().enumerate() {
        if let Some(limit) = daily_limit {
            if replied_today >= limit {
                emit_log(
                    app,
                    log_level::WARN,
                    Some(task_id),
                    &format!(
                        "Tài khoản '{}' đã chạm giới hạn {}/{} bình luận hôm nay → dừng gửi các bài còn lại.",
                        account.shortcut_name, replied_today, limit
                    ),
                );
                break;
            }
        }
        if cancel_flag
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            emit_log(
                app,
                log_level::WARN,
                Some(task_id),
                "Đã dừng gửi bình luận hàng loạt theo yêu cầu.",
            );
            break;
        }

        emit_log(
            app,
            log_level::INFO,
            Some(task_id),
            &format!(
                "[{}/{}] Đang gửi bình luận bằng '{}'...",
                idx + 1,
                posts.len(),
                account.shortcut_name
            ),
        );

        let reply_text = post.reply_text.trim();
        let step_res = async {
            if idx > 0 {
                session.navigate(&post.post_url).await?;
            }
            send_comment_on_session(
                db,
                &mut session,
                &account,
                reply_text,
                task.like_before_comment,
                include_replied,
            )
            .await
        }
        .await;

        match step_res {
            Ok(()) => {
                if let Err(e) =
                    db.update_post_status(post.id, post_status::REPLIED, reply_text, "")
                {
                    res.failed += 1;
                    emit_log(
                        app,
                        log_level::ERROR,
                        Some(task_id),
                        &format!("Lỗi cập nhật DB bài #{}: {}", post.id, e),
                    );
                } else {
                    res.sent += 1;
                    replied_today += 1;
                    emit_log(
                        app,
                        log_level::SUCCESS,
                        Some(task_id),
                        &format!("[{}/{}] Đã gửi bình luận thành công!", idx + 1, posts.len()),
                    );
                }
                let _ = app.emit(events::DATA_UPDATED, ());
            }
            Err(err) => {
                let err_str = err.to_string();
                if is_facebook_auth_error(&err) {
                    emit_log(
                        app,
                        log_level::ERROR,
                        Some(task_id),
                        &format!("Dừng đợt gửi do lỗi phiên đăng nhập: {}", err_str),
                    );
                    auth_abort_err = Some(err_str);
                    break;
                }
                res.failed += 1;
                let _ =
                    db.update_post_status(post.id, post_status::FAILED, reply_text, &err_str);
                emit_log(
                    app,
                    log_level::ERROR,
                    Some(task_id),
                    &format!("[{}/{}] Lỗi gửi bình luận: {}", idx + 1, posts.len(), err_str),
                );
                let _ = app.emit(events::DATA_UPDATED, ());
            }
        }

        if idx + 1 < posts.len()
            && !cancel_flag
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::Relaxed))
        {
            let delay = random_reply_delay(task.reply_delay_min_sec, task.reply_delay_max_sec);
            tokio::time::sleep(delay).await;
        }
    }

    session.finish().await;

    if let Some(auth_err) = auth_abort_err {
        let _ = app.emit(events::DATA_UPDATED, ());
        return Err(auth_err);
    }

    emit_log(
        app,
        log_level::INFO,
        Some(task_id),
        &format!(
            "Hoàn tất gửi bình luận cho '{}': thành công {}/{}{}",
            task.name,
            res.sent,
            res.total,
            if res.failed > 0 {
                format!(", lỗi {}", res.failed)
            } else {
                String::new()
            }
        ),
    );
    let _ = app.emit(events::DATA_UPDATED, ());
    Ok(res)
}

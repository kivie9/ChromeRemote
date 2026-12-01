use anyhow::{anyhow, Result};
use std::time::Duration;

use crate::cdp::ChromeSession;
use crate::constants::timings;
use crate::db::{Account, AppSettings, Database};
use crate::profiles::resolve_chrome_launch_context;
use crate::utils::truncate_chars;

use super::dom_scripts::{
    build_check_comment_submit_js, build_check_existing_comment_js, CLICK_COMMENT_SUBMIT_BTN_JS,
    FOCUS_COMMENT_BOX_JS, LIKE_POST_JS,
};
use super::{ensure_facebook_logged_in, verify_facebook_account_identity};

/// Mở 1 phiên Chrome duy nhất cho tài khoản và đi thẳng tới `initial_url`.
/// Có thể tái sử dụng phiên này qua `session.navigate(next_url)` để gửi nhiều bình luận liên tiếp.
pub async fn open_comment_session(
    settings: &AppSettings,
    account: &Account,
    initial_url: &str,
) -> Result<ChromeSession> {
    if initial_url.trim().is_empty() {
        return Err(anyhow!(
            "Bài viết này không có đường dẫn trực tiếp để mở bình luận."
        ));
    }
    let launch_ctx = resolve_chrome_launch_context(settings)?;
    ChromeSession::launch(
        &launch_ctx.chrome_exe,
        &launch_ctx.user_data_dir,
        &account.profile_dir,
        settings.debug_port,
        initial_url,
        true,
        settings.close_chrome_after_run,
    )
    .await
}

/// Gửi bình luận trên tab hiện tại của `ChromeSession` và chờ Facebook xác nhận đã đăng xong.
/// Khi `skip_duplicate_check = false`, kiểm tra trước xem bình luận cùng nội dung đã xuất hiện trên bài viết chưa.
pub async fn send_comment_on_session(
    db: &Database,
    session: &mut ChromeSession,
    account: &Account,
    reply_text: &str,
    like_before_comment: bool,
    skip_duplicate_check: bool,
) -> Result<()> {
    // Kiểm tra đăng nhập / Checkpoint và danh tính c_user trước khi tương tác
    ensure_facebook_logged_in(session, &account.shortcut_name).await?;
    verify_facebook_account_identity(db, session, account).await?;

    let snippet = truncate_chars(reply_text.trim(), timings::RESPONDER_SNIPPET_CHECK_CHARS);

    // Chống gửi trùng khi thử lại bài từng timeout xác nhận (bỏ qua nếu người dùng chủ động bấm Trả lời lại)
    if !skip_duplicate_check && snippet.chars().count() >= timings::RESPONDER_EXISTING_CHECK_MIN_CHARS
    {
        let existing_js = build_check_existing_comment_js(&snippet);
        if let Ok(val) = session.eval_json(&existing_js).await {
            if val.get("exists").and_then(|v| v.as_bool()).unwrap_or(false) {
                return Ok(());
            }
        }
    }

    if like_before_comment {
        if let Ok(like_res) = session.eval_json(LIKE_POST_JS).await {
            if like_res
                .get("liked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                tokio::time::sleep(Duration::from_millis(timings::RESPONDER_LIKE_WAIT_MS)).await;
            }
        }
    }

    let mut last_focus_reason = String::from("Không thể focus ô bình luận");
    let mut focused = false;
    for _ in 0..timings::RESPONDER_FOCUS_MAX_ATTEMPTS {
        let focus_res = session.eval_json(FOCUS_COMMENT_BOX_JS).await?;
        if focus_res.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
            focused = true;
            break;
        }
        if let Some(reason) = focus_res.get("reason").and_then(|v| v.as_str()) {
            last_focus_reason = reason.to_string();
        }
        tokio::time::sleep(Duration::from_millis(timings::RESPONDER_FOCUS_POLL_MS)).await;
    }
    if !focused {
        return Err(anyhow!("{}", last_focus_reason));
    }

    tokio::time::sleep(Duration::from_millis(timings::RESPONDER_FOCUS_WAIT_MS)).await;
    session.insert_text(reply_text).await?;
    tokio::time::sleep(Duration::from_millis(timings::RESPONDER_TYPE_WAIT_MS)).await;
    session.press_enter().await?;

    let check_js = build_check_comment_submit_js(&snippet);

    let mut confirmed = false;
    let mut stable_streak: usize = 0;

    for attempt in 0..timings::RESPONDER_CONFIRM_MAX_ATTEMPTS {
        tokio::time::sleep(Duration::from_millis(timings::RESPONDER_CONFIRM_POLL_MS)).await;
        if let Ok(val) = session.eval_json(&check_js).await {
            let comment_blocked = val
                .get("comment_blocked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let block_reason = val
                .get("block_reason")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let pending_approval = val
                .get("pending_approval")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            if comment_blocked {
                return Err(anyhow!(
                    "Facebook chặn/tắt bình luận: {}",
                    if block_reason.is_empty() {
                        "Không thể đăng bình luận"
                    } else {
                        block_reason
                    }
                ));
            }

            let box_empty = val
                .get("box_empty")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let is_posting = val
                .get("is_posting")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let has_faded_comment = val
                .get("has_faded_comment")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let comment_visible = val
                .get("comment_visible")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);

            if is_posting || has_faded_comment {
                stable_streak = 0;
                continue;
            }

            if comment_visible || pending_approval {
                stable_streak += 1;
                if stable_streak >= timings::RESPONDER_CONFIRM_STABLE_STREAK {
                    confirmed = true;
                    break;
                }
            } else if box_empty {
                stable_streak += 1;
                if stable_streak >= timings::RESPONDER_CONFIRM_BOX_ONLY_STREAK {
                    confirmed = true;
                    break;
                }
            } else {
                stable_streak = 0;
                if attempt == timings::RESPONDER_FALLBACK_SUBMIT_ATTEMPT {
                    let _ = session.eval_json(CLICK_COMMENT_SUBMIT_BTN_JS).await;
                }
            }
        }
    }

    // Chờ thêm một khoảng an toàn để request mạng của Facebook hoàn tất hẳn trước khi chuyển bài / đóng tab
    tokio::time::sleep(Duration::from_secs(timings::RESPONDER_POST_CONFIRM_SETTLE_SECS)).await;

    if !confirmed {
        // Kiểm tra lại thêm 1 lần sau khi đã chờ settle để tránh đánh nhầm failed khi mạng chậm
        if let Ok(val) = session.eval_json(&check_js).await {
            if val
                .get("comment_blocked")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                let block_reason = val
                    .get("block_reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                return Err(anyhow!(
                    "Facebook chặn/tắt bình luận: {}",
                    if block_reason.is_empty() {
                        "Không thể đăng bình luận"
                    } else {
                        block_reason
                    }
                ));
            }
            let box_empty = val.get("box_empty").and_then(|v| v.as_bool()).unwrap_or(false);
            let is_posting = val
                .get("is_posting")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let has_faded_comment = val
                .get("has_faded_comment")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let comment_visible = val
                .get("comment_visible")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let pending_approval = val
                .get("pending_approval")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if comment_visible
                || pending_approval
                || (box_empty && !is_posting && !has_faded_comment)
            {
                confirmed = true;
            }
        }
    }

    if !confirmed {
        return Err(anyhow!(
            "Hết thời gian chờ xác nhận gửi bình luận (mạng chậm hoặc Facebook phản hồi chậm). Hãy mở bài kiểm tra trước khi gửi lại để tránh bình luận trùng."
        ));
    }

    Ok(())
}

/// Mở bài viết đã duyệt bằng Chrome của tài khoản và gửi 1 bình luận đơn lẻ.
pub async fn approve_and_send_comment(
    db: &Database,
    settings: &AppSettings,
    account: &Account,
    post_url: &str,
    reply_text: &str,
    like_before_comment: bool,
    skip_duplicate_check: bool,
) -> Result<()> {
    let mut session = open_comment_session(settings, account, post_url).await?;
    let send_res = send_comment_on_session(
        db,
        &mut session,
        account,
        reply_text,
        like_before_comment,
        skip_duplicate_check,
    )
    .await;
    session.finish().await;
    send_res
}

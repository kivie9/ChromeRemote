use anyhow::Result;
use std::fmt;

use crate::cdp::ChromeSession;
use crate::db::{Account, Database};

mod dom_scripts;
pub mod evaluator;
mod responder;
mod scanner;
pub mod time_parser;
pub mod url;

pub use evaluator::{evaluate_content_with_rule, evaluate_saved_post};
pub use responder::{approve_and_send_comment, open_comment_session, send_comment_on_session};
pub use scanner::{run_facebook_task, TaskRunSummary};
pub use time_parser::parse_post_age_minutes;
pub use url::ensure_group_chronological_url;

/// Lỗi xác thực phiên Facebook (chưa đăng nhập hoặc dính Checkpoint).
#[derive(Debug)]
pub struct FacebookAuthError(pub String);

impl fmt::Display for FacebookAuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FacebookAuthError {}

pub fn is_facebook_auth_error(err: &anyhow::Error) -> bool {
    err.downcast_ref::<FacebookAuthError>().is_some()
}

/// Kiểm tra tab hiện tại có đang ở trạng thái đã đăng nhập Facebook bình thường hay không.
/// Trả về `(url, title)` nếu hợp lệ; trả về `FacebookAuthError` nếu dính Checkpoint hoặc chưa đăng nhập.
pub async fn ensure_facebook_logged_in(
    session: &mut ChromeSession,
    account_name: &str,
) -> Result<(String, String)> {
    let login_state = session.eval_json(dom_scripts::CHECK_LOGIN_JS).await?;
    let page_url = login_state
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let page_title = login_state
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if login_state
        .get("checkpoint")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return Err(FacebookAuthError(format!(
            "Tài khoản '{}' đang bị Facebook yêu cầu xác minh (Checkpoint). Hãy mở Chrome thủ công để kiểm tra.",
            account_name
        ))
        .into());
    }
    if login_state
        .get("needs_login")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        return Err(FacebookAuthError(format!(
            "Tài khoản '{}' chưa đăng nhập Facebook. Hãy bấm 'Mở Chrome' ở mục Tài khoản để đăng nhập trước.",
            account_name
        ))
        .into());
    }

    Ok((page_url, page_title))
}

/// Kiểm tra cookie `c_user` hiện tại trên Chrome có khớp với tài khoản đã gắn hay không.
/// Nếu tài khoản chưa từng lưu `fb_uid`, tự động lưu lần đầu để bảo vệ các lần chạy sau.
pub async fn verify_facebook_account_identity(
    db: &Database,
    session: &mut ChromeSession,
    account: &Account,
) -> Result<Option<String>> {
    match session.get_facebook_c_user().await {
        Ok(Some(uid)) => {
            let expected = account.fb_uid.trim();
            if expected.is_empty() {
                let _ = db.update_account_fb_uid(account.id, &uid);
                return Ok(Some(uid));
            }
            if expected != uid {
                return Err(FacebookAuthError(format!(
                    "Chrome đang mở tài khoản Facebook khác (UID {} ≠ UID đã gắn {} cho '{}'). Đã dừng để tránh thao tác nhầm nick!",
                    uid, expected, account.shortcut_name
                ))
                .into());
            }
            Ok(Some(uid))
        }
        Ok(None) | Err(_) => {
            if !account.fb_uid.trim().is_empty() {
                return Err(FacebookAuthError(format!(
                    "Không đọc được cookie phiên đăng nhập Facebook (c_user) của '{}'. Hãy kiểm tra lại đăng nhập trước khi chạy.",
                    account.shortcut_name
                ))
                .into());
            }
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::time_parser::snippet;
    use super::*;
    use chrono::{Local, TimeZone};

    fn sample_now() -> chrono::DateTime<Local> {
        Local.with_ymd_and_hms(2026, 11, 30, 10, 0, 0).unwrap()
    }

    #[test]
    fn test_parse_post_age_minutes_relative() {
        let now = sample_now();
        assert_eq!(parse_post_age_minutes("Vừa xong", now), Some(0));
        assert_eq!(parse_post_age_minutes("Just now", now), Some(0));
        assert_eq!(parse_post_age_minutes("45 giây", now), Some(0));
        assert_eq!(parse_post_age_minutes("15 phút", now), Some(15));
        assert_eq!(parse_post_age_minutes("15 phút trước", now), Some(15));
        assert_eq!(parse_post_age_minutes("1 giờ", now), Some(60));
        assert_eq!(parse_post_age_minutes("2 tiếng trước", now), Some(120));
        assert_eq!(parse_post_age_minutes("3h", now), Some(180));
        assert_eq!(parse_post_age_minutes("5 ngày", now), Some(5 * 24 * 60));
        assert_eq!(parse_post_age_minutes("5 days ago", now), Some(5 * 24 * 60));
        assert_eq!(parse_post_age_minutes("2 tuần", now), Some(14 * 24 * 60));
        assert_eq!(parse_post_age_minutes("2 tháng", now), Some(60 * 24 * 60));
    }

    #[test]
    fn test_parse_post_age_minutes_absolute() {
        let now = sample_now(); // 2026-11-30 10:00
        assert_eq!(
            parse_post_age_minutes("Hôm qua lúc 08:00", now),
            Some(26 * 60)
        );
        assert_eq!(
            parse_post_age_minutes("25 tháng 11 lúc 10:00", now),
            Some(5 * 24 * 60)
        );
        assert_eq!(
            parse_post_age_minutes("25 thg 11 lúc 10:00", now),
            Some(5 * 24 * 60)
        );
        assert_eq!(
            parse_post_age_minutes("November 25 at 10:00 AM", now),
            Some(5 * 24 * 60)
        );
        assert_eq!(
            parse_post_age_minutes("25 Nov 2026 at 10:00 AM", now),
            Some(5 * 24 * 60)
        );
        // Format chính xác từ div[aria-hidden="true"] của Facebook
        assert_eq!(
            parse_post_age_minutes("Thứ Hai, 30 Tháng 11, 2026 lúc 08:45", now),
            Some(75)
        );
        assert_eq!(
            parse_post_age_minutes("khoảng 1 giờ trước", now),
            Some(60)
        );
    }

    #[test]
    fn test_ensure_group_chronological_url() {
        assert_eq!(
            ensure_group_chronological_url("https://www.facebook.com/groups/onthi123"),
            "https://www.facebook.com/groups/onthi123?sorting_setting=CHRONOLOGICAL"
        );
        assert_eq!(
            ensure_group_chronological_url("https://www.facebook.com/groups/onthi123/"),
            "https://www.facebook.com/groups/onthi123/?sorting_setting=CHRONOLOGICAL"
        );
        assert_eq!(
            ensure_group_chronological_url("https://www.facebook.com/groups/onthi123/?ref=share"),
            "https://www.facebook.com/groups/onthi123/?ref=share&sorting_setting=CHRONOLOGICAL"
        );
        assert_eq!(
            ensure_group_chronological_url(
                "https://www.facebook.com/groups/onthi123/?sorting_setting=TOP_POSTS"
            ),
            "https://www.facebook.com/groups/onthi123/?sorting_setting=CHRONOLOGICAL"
        );
        assert_eq!(
            ensure_group_chronological_url("https://www.facebook.com/somepage"),
            "https://www.facebook.com/somepage"
        );
        assert_eq!(
            ensure_group_chronological_url("https://www.facebook.com/groups/onthi123/posts/999/"),
            "https://www.facebook.com/groups/onthi123/posts/999/"
        );
    }

    #[test]
    fn test_snippet_multibyte_utf8() {
        assert_eq!(snippet("Ôn thi tiếng Việt", 6), "Ôn thi...");
        assert_eq!(snippet("Ngắn", 10), "Ngắn");
    }
}

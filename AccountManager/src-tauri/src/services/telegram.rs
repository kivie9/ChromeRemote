//! Dịch vụ gửi báo cáo nhiệm vụ qua Telegram Bot API.

use anyhow::{anyhow, Result};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::OnceLock;
use std::time::Duration;
use tauri::AppHandle;

use crate::constants::{defaults, log_level, task_mode, telegram_target_type, urls};
use crate::db::TelegramConfig;
use crate::facebook::TaskRunSummary;
use crate::scheduler::emit_log;
use crate::services::posts::{BatchEvalResult, BatchReplyResult};
use crate::utils::{now_timestamp, truncate_chars};

const ERROR_SNIPPET_MAX_CHARS: usize = 700;
const TEST_MESSAGE_TITLE: &str = "🔔 <b>Kết nối Telegram thành công!</b>";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TelegramDetectedChat {
    pub target_type: String,
    pub chat_id: String,
    pub topic_id: String,
    pub reply_to_message_id: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct TaskCompletionReport {
    pub task_id: i64,
    pub task_name: String,
    pub account_name: String,
    pub rule_name: String,
    pub task_mode: String,
    pub duration_secs: u64,
    pub was_cancelled: bool,
    pub scan: Option<TaskRunSummary>,
    pub eval: Option<BatchEvalResult>,
    pub eval_error: Option<String>,
    pub reply: Option<BatchReplyResult>,
    pub reply_error: Option<String>,
    pub fatal_error: Option<String>,
}

fn shared_http_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(defaults::TELEGRAM_HTTP_TIMEOUT_SEC))
            .build()
            .expect("valid shared reqwest client for Telegram")
    })
}

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn format_duration(secs: u64) -> String {
    let hours = secs / 3600;
    let mins = (secs % 3600) / 60;
    let rem_secs = secs % 60;
    if hours > 0 {
        format!("{}g {:02}p {:02}s", hours, mins, rem_secs)
    } else if mins > 0 {
        format!("{}p {:02}s", mins, rem_secs)
    } else {
        format!("{}s", rem_secs)
    }
}

fn task_mode_label(mode: &str) -> &str {
    match mode {
        task_mode::AUTO_REPLY => "Tự động trả lời",
        task_mode::MANUAL_APPROVE => "Chờ duyệt tay",
        _ => mode,
    }
}

fn sanitize_error_text(raw: &str) -> String {
    let trimmed = raw.trim();
    let clipped = truncate_chars(trimmed, ERROR_SNIPPET_MAX_CHARS);
    if clipped.chars().count() < trimmed.chars().count() {
        escape_html(&format!("{}...", clipped))
    } else {
        escape_html(&clipped)
    }
}

pub fn format_task_report(report: &TaskCompletionReport, timestamp: &str) -> String {
    let task_name = escape_html(&report.task_name);
    let account_name = escape_html(&report.account_name);
    let rule_name = escape_html(&report.rule_name);
    let duration = format_duration(report.duration_secs);
    let ts = escape_html(timestamp);

    let mut lines: Vec<String> = Vec::new();

    if let Some(fatal) = &report.fatal_error {
        lines.push("❌ <b>Nhiệm vụ gặp lỗi</b>".to_string());
        lines.push(format!("• <b>Nhiệm vụ:</b> {}", task_name));
        lines.push(format!("• <b>Tài khoản:</b> {}", account_name));
        lines.push(format!("• <b>Chế độ:</b> {}", escape_html(task_mode_label(&report.task_mode))));
        lines.push(String::new());
        lines.push(format!("⚠️ <b>Chi tiết lỗi:</b>\n<code>{}</code>", sanitize_error_text(fatal)));
        lines.push(String::new());
        lines.push(format!("⏱ <b>Thời lượng:</b> {} · 🕒 <code>{}</code>", duration, ts));
        return finalize_message_length(lines.join("\n"));
    }

    let header = if report.was_cancelled {
        "⏹ <b>Nhiệm vụ đã dừng giữa chừng</b>"
    } else {
        "✅ <b>Hoàn tất nhiệm vụ</b>"
    };
    lines.push(header.to_string());
    lines.push(format!("• <b>Nhiệm vụ:</b> {}", task_name));
    lines.push(format!("• <b>Tài khoản:</b> {}", account_name));
    lines.push(format!("• <b>Chế độ:</b> {}", escape_html(task_mode_label(&report.task_mode))));

    if let Some(scan) = &report.scan {
        lines.push(String::new());
        lines.push("📊 <b>Kết quả quét bài viết:</b>".to_string());
        lines.push(format!("• Tổng bài quét: <b>{}</b>", scan.scanned));
        lines.push(format!("• Bài mới lưu: <b>{}</b>", scan.saved_new));
        lines.push(format!("• Bài trùng: <b>{}</b>", scan.skipped_seen));
        if scan.skipped_too_old > 0 {
            lines.push(format!("• Quá hạn thời gian: <b>{}</b>", scan.skipped_too_old));
        }
        if scan.skipped_author > 0 {
            lines.push(format!("• Lọc tác giả: <b>{}</b>", scan.skipped_author));
        }
    }

    if report.eval.is_some() || report.eval_error.is_some() {
        lines.push(String::new());
        lines.push(format!("🤖 <b>Đánh giá quy tắc ({}):</b>", rule_name));
        if let Some(eval) = &report.eval {
            lines.push(format!("• Đã đánh giá: <b>{}</b>", eval.evaluated));
            lines.push(format!("• Khớp quy tắc: <b>{}</b>", eval.matched));
            lines.push(format!("• Bỏ qua: <b>{}</b>", eval.ignored));
            if eval.errors > 0 {
                lines.push(format!("• Lỗi đánh giá: <b>{}</b>", eval.errors));
            }
        }
        if let Some(eval_err) = &report.eval_error {
            lines.push(format!("• ⚠️ Lỗi chấm AI: <code>{}</code>", sanitize_error_text(eval_err)));
        }
    }

    lines.push(String::new());
    lines.push("💬 <b>Trả lời bài viết:</b>".to_string());
    if let Some(reply) = &report.reply {
        lines.push(format!("• Đã trả lời: <b>{}/{}</b>", reply.sent, reply.total));
        if reply.failed > 0 {
            lines.push(format!("• Lỗi gửi: <b>{}</b>", reply.failed));
        }
        let still_pending = reply.total.saturating_sub(reply.sent + reply.failed);
        if still_pending > 0 {
            lines.push(format!("• Còn chờ duyệt: <b>{}</b>", still_pending));
        }
    } else if let Some(reply_err) = &report.reply_error {
        lines.push(format!("• ⚠️ Lỗi tự động trả lời: <code>{}</code>", sanitize_error_text(reply_err)));
    } else if report.task_mode == task_mode::MANUAL_APPROVE {
        let matched = report.eval.as_ref().map(|e| e.matched).unwrap_or(0);
        lines.push("• Đã trả lời: <b>0</b>".to_string());
        if matched > 0 {
            lines.push(format!("• Chờ duyệt tay: <b>{}</b> bài", matched));
        }
    } else {
        lines.push("• Đã trả lời: <b>0</b>".to_string());
    }

    lines.push(String::new());
    lines.push(format!("⏱ <b>Thời lượng:</b> {} · 🕒 <code>{}</code>", duration, ts));

    finalize_message_length(lines.join("\n"))
}

fn finalize_message_length(text: String) -> String {
    if text.chars().count() <= defaults::TELEGRAM_MAX_MESSAGE_CHARS {
        text
    } else {
        let limit = defaults::TELEGRAM_MAX_MESSAGE_CHARS.saturating_sub(3);
        format!("{}...", truncate_chars(&text, limit))
    }
}

fn telegram_endpoint(bot_token: &str, method: &str) -> String {
    format!("{}/bot{}/{}", urls::TELEGRAM_API_BASE, bot_token.trim(), method)
}

fn map_reqwest_error(err: &reqwest::Error) -> anyhow::Error {
    if err.is_timeout() {
        anyhow!("Hết thời gian chờ kết nối tới máy chủ Telegram.")
    } else if err.is_connect() {
        anyhow!("Không thể kết nối tới máy chủ Telegram (kiểm tra mạng hoặc tường lửa).")
    } else {
        anyhow!("Lỗi mạng khi giao tiếp với Telegram Bot API.")
    }
}

async fn send_telegram_json(req: reqwest::RequestBuilder) -> Result<Value> {
    let resp = req.send().await.map_err(|e| map_reqwest_error(&e))?;
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    let parsed: Option<Value> = serde_json::from_str(&body).ok();

    if !status.is_success() {
        let desc = parsed
            .as_ref()
            .and_then(|v| v.get("description"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Yêu cầu không thành công");
        return Err(anyhow!("Telegram API lỗi ({}): {}", status.as_u16(), desc));
    }

    let val = parsed.ok_or_else(|| anyhow!("Phản hồi từ Telegram không phải JSON hợp lệ."))?;
    let ok = val.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    if !ok {
        let desc = val
            .get("description")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Telegram từ chối yêu cầu");
        return Err(anyhow!("Telegram API lỗi: {}", desc));
    }
    Ok(val)
}

pub fn parse_positive_id(raw: &str, field_name: &str) -> Result<Option<i64>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let id = trimmed.parse::<i64>().ok().filter(|&v| v > 0).ok_or_else(|| {
        anyhow!(
            "{} không hợp lệ (cần là số nguyên dương, vd: 42).",
            field_name
        )
    })?;
    Ok(Some(id))
}

pub fn build_send_message_payload(config: &TelegramConfig, html_text: &str) -> Result<Value> {
    let target_chat = config.chat_id.trim();
    if target_chat.is_empty() {
        return Err(anyhow!("Chưa nhập Telegram Chat ID."));
    }

    let mut payload = json!({
        "chat_id": target_chat,
        "text": html_text,
        "parse_mode": "HTML",
        "disable_web_page_preview": true,
    });

    match config.target_type.as_str() {
        telegram_target_type::TOPIC => {
            let tid = parse_positive_id(&config.topic_id, "Topic ID")?.ok_or_else(|| {
                anyhow!("Vui lòng nhập Topic ID cho kiểu gửi vào Topic.")
            })?;
            // Topic General mặc định có ID = 1; Telegram API yêu cầu bỏ qua message_thread_id khi gửi vào General.
            if tid > 1 {
                if let Some(obj) = payload.as_object_mut() {
                    obj.insert("message_thread_id".to_string(), json!(tid));
                }
            }
        }
        telegram_target_type::CHANNEL_COMMENT => {
            let mid = parse_positive_id(&config.reply_to_message_id, "ID bài đăng (Message ID)")?
                .ok_or_else(|| {
                    anyhow!("Vui lòng nhập ID bài đăng (Message ID) trong nhóm thảo luận.")
                })?;
            if let Some(obj) = payload.as_object_mut() {
                obj.insert("reply_parameters".to_string(), json!({ "message_id": mid }));
            }
        }
        _ => {}
    }

    Ok(payload)
}

pub async fn send_message(config: &TelegramConfig, html_text: &str) -> Result<()> {
    let token = config.bot_token.trim();
    if token.is_empty() {
        return Err(anyhow!("Chưa nhập Telegram Bot Token."));
    }
    let payload = build_send_message_payload(config, html_text)?;
    let url = telegram_endpoint(token, "sendMessage");
    let client = shared_http_client();
    let req = client.post(&url).json(&payload);
    send_telegram_json(req).await?;
    Ok(())
}

pub async fn test_connection(config: &TelegramConfig) -> Result<String> {
    let ts = escape_html(&now_timestamp());
    let msg = format!(
        "{}\nỨng dụng <b>AccountManager</b> đã sẵn sàng gửi báo cáo nhiệm vụ.\n🕒 <code>{}</code>",
        TEST_MESSAGE_TITLE, ts
    );
    send_message(config, &msg).await?;
    Ok("Đã gửi tin nhắn kiểm tra tới Telegram thành công!".to_string())
}

fn format_chat_label(chat: &Value) -> String {
    if let Some(title) = chat
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return title.to_string();
    }

    let first = chat
        .get("first_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let last = chat
        .get("last_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let full_name = [first, last]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    let username = chat
        .get("username")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    match (full_name.is_empty(), username) {
        (false, Some(u)) => format!("{} (@{})", full_name, u),
        (false, None) => full_name,
        (true, Some(u)) => format!("@{}", u),
        (true, None) => chat
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("Telegram Chat")
            .to_string(),
    }
}

fn extract_message_obj_from_update(update: &Value) -> Option<&Value> {
    update
        .get("message")
        .or_else(|| update.get("channel_post"))
        .or_else(|| update.get("edited_message"))
        .or_else(|| update.get("callback_query").and_then(|c| c.get("message")))
}

struct ExtractedTarget<'a> {
    chat: &'a Value,
    target_type: &'static str,
    topic_id: String,
    reply_to_message_id: String,
    topic_name: Option<String>,
}

fn extract_positive_i64(obj: &Value, key: &str) -> Option<i64> {
    obj.get(key).and_then(|v| v.as_i64()).filter(|&id| id > 0)
}

fn extract_target_from_update(update: &Value) -> Option<ExtractedTarget<'_>> {
    if let Some(msg) = extract_message_obj_from_update(update) {
        let chat = msg.get("chat")?;
        let is_topic = msg
            .get("is_topic_message")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let thread_id = extract_positive_i64(msg, "message_thread_id");

        if is_topic {
            if let Some(tid) = thread_id {
                let topic_name = msg
                    .get("reply_to_message")
                    .and_then(|r| r.get("forum_topic_created"))
                    .and_then(|f| f.get("name"))
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string);
                return Some(ExtractedTarget {
                    chat,
                    target_type: telegram_target_type::TOPIC,
                    topic_id: tid.to_string(),
                    reply_to_message_id: String::new(),
                    topic_name,
                });
            }
        }

        let auto_forward_id = if msg
            .get("is_automatic_forward")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            extract_positive_i64(msg, "message_id")
        } else {
            msg.get("reply_to_message")
                .filter(|r| {
                    r.get("is_automatic_forward")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                })
                .and_then(|r| extract_positive_i64(r, "message_id"))
        }
        .or(if !is_topic { thread_id } else { None });

        if let Some(reply_id) = auto_forward_id {
            return Some(ExtractedTarget {
                chat,
                target_type: telegram_target_type::CHANNEL_COMMENT,
                topic_id: String::new(),
                reply_to_message_id: reply_id.to_string(),
                topic_name: None,
            });
        }

        return Some(ExtractedTarget {
            chat,
            target_type: telegram_target_type::CHAT,
            topic_id: String::new(),
            reply_to_message_id: String::new(),
            topic_name: None,
        });
    }

    update
        .get("my_chat_member")
        .and_then(|m| m.get("chat"))
        .map(|chat| ExtractedTarget {
            chat,
            target_type: telegram_target_type::CHAT,
            topic_id: String::new(),
            reply_to_message_id: String::new(),
            topic_name: None,
        })
}

pub fn extract_latest_chat_from_updates(val: &Value) -> Option<TelegramDetectedChat> {
    let updates = val.get("result")?.as_array()?;
    for update in updates.iter().rev() {
        let Some(target) = extract_target_from_update(update) else {
            continue;
        };
        let Some(id_val) = target.chat.get("id") else {
            continue;
        };
        let chat_id = if let Some(num) = id_val.as_i64() {
            num.to_string()
        } else if let Some(s) = id_val.as_str() {
            s.trim().to_string()
        } else {
            continue;
        };
        if chat_id.is_empty() {
            continue;
        }
        let chat_label = format_chat_label(target.chat);
        let label = if target.target_type == telegram_target_type::CHANNEL_COMMENT {
            format!("{} (Comments bài #{})", chat_label, target.reply_to_message_id)
        } else if let Some(tname) = target.topic_name {
            format!("{} / {}", chat_label, tname)
        } else {
            chat_label
        };
        return Some(TelegramDetectedChat {
            target_type: target.target_type.to_string(),
            chat_id,
            topic_id: target.topic_id,
            reply_to_message_id: target.reply_to_message_id,
            label,
        });
    }
    None
}

pub async fn detect_chat_id(bot_token: &str) -> Result<TelegramDetectedChat> {
    let token = bot_token.trim();
    if token.is_empty() {
        return Err(anyhow!("Vui lòng nhập Bot Token trước khi tự lấy Chat ID."));
    }
    let url = telegram_endpoint(token, "getUpdates");
    let client = shared_http_client();
    let req = client.get(&url);
    let val = send_telegram_json(req).await?;

    extract_latest_chat_from_updates(&val).ok_or_else(|| {
        anyhow!(
            "Chưa tìm thấy tin nhắn nào gửi tới bot. Hãy mở bot trên Telegram, bấm /start hoặc nhắn 1 tin bất kỳ rồi thử lại."
        )
    })
}

pub async fn notify_task_completion(
    app: &AppHandle,
    config: &TelegramConfig,
    report: &TaskCompletionReport,
) {
    if !config.enabled {
        return;
    }
    let is_error = report.fatal_error.is_some();
    if is_error && !config.notify_on_task_error {
        return;
    }
    if !is_error && !config.notify_on_task_complete {
        return;
    }

    if config.bot_token.trim().is_empty() || config.chat_id.trim().is_empty() {
        emit_log(
            app,
            log_level::WARN,
            Some(report.task_id),
            "Telegram đang bật nhưng thiếu Bot Token hoặc Chat ID → bỏ qua gửi báo cáo.",
        );
        return;
    }

    let message = format_task_report(report, &now_timestamp());
    match send_message(config, &message).await {
        Ok(()) => {
            emit_log(
                app,
                log_level::INFO,
                Some(report.task_id),
                "Đã gửi báo cáo nhiệm vụ tới Telegram",
            );
        }
        Err(err) => {
            emit_log(
                app,
                log_level::WARN,
                Some(report.task_id),
                &format!("Không thể gửi báo cáo Telegram: {}", err),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_html() {
        assert_eq!(
            escape_html("A & B <script>alert(1)</script> > 0"),
            "A &amp; B &lt;script&gt;alert(1)&lt;/script&gt; &gt; 0"
        );
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(0), "0s");
        assert_eq!(format_duration(45), "45s");
        assert_eq!(format_duration(125), "2p 05s");
        assert_eq!(format_duration(3665), "1g 01p 05s");
    }

    #[test]
    fn test_format_task_report_auto_reply_and_html_escape() {
        let report = TaskCompletionReport {
            task_id: 1,
            task_name: "Quét <Nhóm> & Page".to_string(),
            account_name: "Nick 01".to_string(),
            rule_name: "Tìm gia sư".to_string(),
            task_mode: task_mode::AUTO_REPLY.to_string(),
            duration_secs: 125,
            was_cancelled: false,
            scan: Some(TaskRunSummary {
                scanned: 12,
                saved_new: 4,
                saved_post_ids: vec![1, 2, 3, 4],
                skipped_seen: 6,
                skipped_too_old: 1,
                skipped_author: 1,
            }),
            eval: Some(BatchEvalResult {
                evaluated: 4,
                matched: 3,
                ignored: 1,
                errors: 0,
            }),
            eval_error: None,
            reply: Some(BatchReplyResult {
                total: 3,
                sent: 2,
                failed: 1,
            }),
            reply_error: None,
            fatal_error: None,
        };

        let text = format_task_report(&report, "2026-12-01 21:00:00");
        assert!(text.contains("✅ <b>Hoàn tất nhiệm vụ</b>"));
        assert!(text.contains("Quét &lt;Nhóm&gt; &amp; Page"));
        assert!(text.contains("Tự động trả lời"));
        assert!(text.contains("Tổng bài quét: <b>12</b>"));
        assert!(text.contains("Bài mới lưu: <b>4</b>"));
        assert!(text.contains("Bài trùng: <b>6</b>"));
        assert!(text.contains("Quá hạn thời gian: <b>1</b>"));
        assert!(text.contains("Lọc tác giả: <b>1</b>"));
        assert!(text.contains("Khớp quy tắc: <b>3</b>"));
        assert!(text.contains("Đã trả lời: <b>2/3</b>"));
        assert!(text.contains("Lỗi gửi: <b>1</b>"));
        assert!(text.contains("2p 05s"));
    }

    #[test]
    fn test_format_task_report_manual_approve_and_zero_new() {
        let manual_report = TaskCompletionReport {
            task_id: 2,
            task_name: "Quét nhóm A".to_string(),
            account_name: "Nick 02".to_string(),
            rule_name: "Rule A".to_string(),
            task_mode: task_mode::MANUAL_APPROVE.to_string(),
            duration_secs: 30,
            was_cancelled: false,
            scan: Some(TaskRunSummary {
                scanned: 5,
                saved_new: 2,
                saved_post_ids: vec![10, 11],
                skipped_seen: 3,
                skipped_too_old: 0,
                skipped_author: 0,
            }),
            eval: Some(BatchEvalResult {
                evaluated: 2,
                matched: 2,
                ignored: 0,
                errors: 0,
            }),
            eval_error: None,
            reply: None,
            reply_error: None,
            fatal_error: None,
        };
        let manual_text = format_task_report(&manual_report, "2026-12-01 21:05:00");
        assert!(manual_text.contains("Chờ duyệt tay"));
        assert!(manual_text.contains("Đã trả lời: <b>0</b>"));
        assert!(manual_text.contains("Chờ duyệt tay: <b>2</b> bài"));

        let zero_new = TaskCompletionReport {
            task_id: 3,
            task_name: "Quét nhóm B".to_string(),
            account_name: "Nick 02".to_string(),
            rule_name: "Rule B".to_string(),
            task_mode: task_mode::AUTO_REPLY.to_string(),
            duration_secs: 18,
            was_cancelled: true,
            scan: Some(TaskRunSummary {
                scanned: 8,
                saved_new: 0,
                saved_post_ids: vec![],
                skipped_seen: 8,
                skipped_too_old: 0,
                skipped_author: 0,
            }),
            eval: None,
            eval_error: None,
            reply: None,
            reply_error: None,
            fatal_error: None,
        };
        let zero_text = format_task_report(&zero_new, "2026-12-01 21:10:00");
        assert!(zero_text.contains("⏹ <b>Nhiệm vụ đã dừng giữa chừng</b>"));
        assert!(zero_text.contains("Bài trùng: <b>8</b>"));
        assert!(zero_text.contains("Đã trả lời: <b>0</b>"));
    }

    #[test]
    fn test_format_task_report_fatal_error() {
        let report = TaskCompletionReport {
            task_id: 4,
            task_name: "Quét nhóm lỗi".to_string(),
            account_name: "Nick 03".to_string(),
            rule_name: "Rule C".to_string(),
            task_mode: task_mode::AUTO_REPLY.to_string(),
            duration_secs: 9,
            was_cancelled: false,
            scan: None,
            eval: None,
            eval_error: None,
            reply: None,
            reply_error: None,
            fatal_error: Some("Tài khoản <Nick 03> bị Checkpoint & cần xác minh".to_string()),
        };
        let text = format_task_report(&report, "2026-12-01 21:15:00");
        assert!(text.contains("❌ <b>Nhiệm vụ gặp lỗi</b>"));
        assert!(text.contains("Tài khoản &lt;Nick 03&gt; bị Checkpoint &amp; cần xác minh"));
    }

    #[test]
    fn test_parse_positive_id() {
        assert_eq!(parse_positive_id("", "Topic ID").unwrap(), None);
        assert_eq!(parse_positive_id("   ", "Topic ID").unwrap(), None);
        assert_eq!(parse_positive_id("42", "Topic ID").unwrap(), Some(42));
        assert_eq!(parse_positive_id("  12345 ", "ID bài đăng").unwrap(), Some(12345));
        assert!(parse_positive_id("0", "Topic ID").is_err());
        assert!(parse_positive_id("-10", "Topic ID").is_err());
        assert!(parse_positive_id("abc", "Topic ID").is_err());
    }

    #[test]
    fn test_build_send_message_payload_all_modes() {
        let chat_cfg = TelegramConfig {
            target_type: telegram_target_type::CHAT.to_string(),
            chat_id: "-100123".to_string(),
            ..TelegramConfig::default()
        };
        let chat_payload = build_send_message_payload(&chat_cfg, "hello").unwrap();
        assert_eq!(chat_payload["chat_id"], "-100123");
        assert!(chat_payload.get("message_thread_id").is_none());
        assert!(chat_payload.get("reply_parameters").is_none());

        let topic_cfg = TelegramConfig {
            target_type: telegram_target_type::TOPIC.to_string(),
            chat_id: "-100123".to_string(),
            topic_id: "42".to_string(),
            ..TelegramConfig::default()
        };
        let topic_payload = build_send_message_payload(&topic_cfg, "hello").unwrap();
        assert_eq!(topic_payload["message_thread_id"], 42);
        assert!(topic_payload.get("reply_parameters").is_none());

        let general_topic_cfg = TelegramConfig {
            target_type: telegram_target_type::TOPIC.to_string(),
            chat_id: "-100123".to_string(),
            topic_id: "1".to_string(),
            ..TelegramConfig::default()
        };
        let general_topic_payload = build_send_message_payload(&general_topic_cfg, "hello").unwrap();
        assert!(general_topic_payload.get("message_thread_id").is_none());

        let missing_topic_cfg = TelegramConfig {
            target_type: telegram_target_type::TOPIC.to_string(),
            chat_id: "-100123".to_string(),
            topic_id: "".to_string(),
            ..TelegramConfig::default()
        };
        assert!(build_send_message_payload(&missing_topic_cfg, "hello").is_err());

        let comment_cfg = TelegramConfig {
            target_type: telegram_target_type::CHANNEL_COMMENT.to_string(),
            chat_id: "-100456".to_string(),
            reply_to_message_id: "1337".to_string(),
            ..TelegramConfig::default()
        };
        let comment_payload = build_send_message_payload(&comment_cfg, "hello").unwrap();
        assert_eq!(comment_payload["chat_id"], "-100456");
        assert_eq!(comment_payload["reply_parameters"]["message_id"], 1337);
        assert!(comment_payload.get("message_thread_id").is_none());

        let missing_comment_cfg = TelegramConfig {
            target_type: telegram_target_type::CHANNEL_COMMENT.to_string(),
            chat_id: "-100456".to_string(),
            reply_to_message_id: "0".to_string(),
            ..TelegramConfig::default()
        };
        assert!(build_send_message_payload(&missing_comment_cfg, "hello").is_err());
    }

    #[test]
    fn test_extract_latest_chat_from_updates() {
        let updates = json!({
            "ok": true,
            "result": [
                {
                    "update_id": 1,
                    "message": {
                        "chat": {
                            "id": 111222333,
                            "type": "private",
                            "first_name": "Van",
                            "last_name": "Long",
                            "username": "vanlong"
                        }
                    }
                },
                {
                    "update_id": 2,
                    "channel_post": {
                        "chat": {
                            "id": -1001234567890_i64,
                            "type": "channel",
                            "title": "Bao cao FB"
                        }
                    }
                }
            ]
        });

        let detected = extract_latest_chat_from_updates(&updates).expect("should detect latest chat");
        assert_eq!(detected.target_type, telegram_target_type::CHAT);
        assert_eq!(detected.chat_id, "-1001234567890");
        assert_eq!(detected.topic_id, "");
        assert_eq!(detected.reply_to_message_id, "");
        assert_eq!(detected.label, "Bao cao FB");

        let topic_updates = json!({
            "ok": true,
            "result": [
                {
                    "update_id": 3,
                    "message": {
                        "message_thread_id": 42,
                        "is_topic_message": true,
                        "chat": {
                            "id": -1001999888777_i64,
                            "type": "supergroup",
                            "title": "Nhom Quan Tri"
                        },
                        "reply_to_message": {
                            "forum_topic_created": {
                                "name": "Bao cao FB"
                            }
                        }
                    }
                }
            ]
        });

        let topic_detected =
            extract_latest_chat_from_updates(&topic_updates).expect("should detect forum topic");
        assert_eq!(topic_detected.target_type, telegram_target_type::TOPIC);
        assert_eq!(topic_detected.chat_id, "-1001999888777");
        assert_eq!(topic_detected.topic_id, "42");
        assert_eq!(topic_detected.reply_to_message_id, "");
        assert_eq!(topic_detected.label, "Nhom Quan Tri / Bao cao FB");

        let direct_channel_comment = json!({
            "ok": true,
            "result": [
                {
                    "update_id": 4,
                    "message": {
                        "message_id": 500,
                        "chat": {
                            "id": -1001112223334_i64,
                            "type": "supergroup",
                            "title": "Nhom Thao Luan"
                        },
                        "reply_to_message": {
                            "message_id": 88,
                            "is_automatic_forward": true
                        }
                    }
                }
            ]
        });
        let direct_comment_detected = extract_latest_chat_from_updates(&direct_channel_comment)
            .expect("should detect direct comment on channel post");
        assert_eq!(
            direct_comment_detected.target_type,
            telegram_target_type::CHANNEL_COMMENT
        );
        assert_eq!(direct_comment_detected.chat_id, "-1001112223334");
        assert_eq!(direct_comment_detected.topic_id, "");
        assert_eq!(direct_comment_detected.reply_to_message_id, "88");
        assert_eq!(direct_comment_detected.label, "Nhom Thao Luan (Comments bài #88)");

        let thread_reply_comment = json!({
            "ok": true,
            "result": [
                {
                    "update_id": 5,
                    "message": {
                        "message_thread_id": 99,
                        "is_topic_message": false,
                        "chat": {
                            "id": -1001112223334_i64,
                            "type": "supergroup",
                            "title": "Nhom Thao Luan"
                        }
                    }
                }
            ]
        });
        let thread_comment_detected = extract_latest_chat_from_updates(&thread_reply_comment)
            .expect("should detect reply inside channel post comment thread");
        assert_eq!(
            thread_comment_detected.target_type,
            telegram_target_type::CHANNEL_COMMENT
        );
        assert_eq!(thread_comment_detected.chat_id, "-1001112223334");
        assert_eq!(thread_comment_detected.topic_id, "");
        assert_eq!(thread_comment_detected.reply_to_message_id, "99");
        assert_eq!(thread_comment_detected.label, "Nhom Thao Luan (Comments bài #99)");

        let empty_updates = json!({ "ok": true, "result": [] });
        assert!(extract_latest_chat_from_updates(&empty_updates).is_none());
    }
}

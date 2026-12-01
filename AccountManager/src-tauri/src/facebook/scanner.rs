use anyhow::Result;
use chrono::Local;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::cdp::ChromeSession;
use crate::constants::{author_filter, log_level, post_status, timings};
use crate::db::{
    clean_post_content, compute_content_hash, compute_post_hash, Account, AppSettings, Database,
    Task,
};
use crate::matcher::normalize_vietnamese;
use crate::profiles::resolve_chrome_launch_context;
use crate::utils::now_timestamp;

use super::dom_scripts::{
    EXPAND_SEE_MORE_JS, EXTRACT_POSTS_JS, PREPARE_NEXT_UNHYDRATED_LINK_JS,
};
use super::{ensure_facebook_logged_in, verify_facebook_account_identity};
use super::time_parser::{format_time_window, parse_post_age_minutes, snippet};
use super::url::ensure_group_chronological_url;

#[derive(Debug, Clone, Deserialize)]
struct ExtractedPost {
    author: String,
    content: String,
    post_url: String,
    post_time: String,
    #[serde(default)]
    in_or_above_viewport: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct ExtractBatchResult {
    url: String,
    title: String,
    article_count: usize,
    posts: Vec<ExtractedPost>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskRunSummary {
    pub scanned: usize,
    pub saved_new: usize,
    pub saved_post_ids: Vec<i64>,
    pub skipped_seen: usize,
    pub skipped_too_old: usize,
    pub skipped_author: usize,
}

fn prepare_author_patterns(names: &[String]) -> Vec<String> {
    names
        .iter()
        .map(|s| normalize_vietnamese(s))
        .filter(|s| !s.is_empty())
        .collect()
}

fn matches_author_filter(author: &str, mode: &str, normalized_patterns: &[String]) -> bool {
    if normalized_patterns.is_empty() {
        return true;
    }
    match mode {
        author_filter::INCLUDE => {
            let author_norm = normalize_vietnamese(author);
            if author_norm.is_empty() {
                return false;
            }
            normalized_patterns
                .iter()
                .any(|pat| author_norm.contains(pat.as_str()))
        }
        author_filter::EXCLUDE => {
            let author_norm = normalize_vietnamese(author);
            if author_norm.is_empty() {
                return true;
            }
            !normalized_patterns
                .iter()
                .any(|pat| author_norm.contains(pat.as_str()))
        }
        _ => true,
    }
}

fn random_delay(min_sec: i32, max_sec: i32) -> Duration {
    let lo = min_sec.max(1) as u64;
    let hi = max_sec.max(lo as i32) as u64;
    let secs = if lo == hi {
        lo
    } else {
        rand::thread_rng().gen_range(lo..=hi)
    };
    Duration::from_secs(secs)
}

/// Chỉ quét bài viết (thời gian đăng, nội dung chính, link bài — không lấy bình luận) và lưu về máy để kiểm tra với AI sau.
pub async fn run_facebook_task<F>(
    db: &Database,
    settings: &AppSettings,
    task: &Task,
    account: &Account,
    cancel_flag: Arc<AtomicBool>,
    log: F,
) -> Result<TaskRunSummary>
where
    F: Fn(&str, &str),
{
    let launch_ctx = resolve_chrome_launch_context(settings)?;

    let target_url = ensure_group_chronological_url(&task.target_url);

    log(
        log_level::INFO,
        &format!(
            "Khởi chạy Chrome profile '{}' (cổng debug {}) → mở: {}",
            account.shortcut_name, settings.debug_port, target_url
        ),
    );

    let mut session = ChromeSession::launch(
        &launch_ctx.chrome_exe,
        &launch_ctx.user_data_dir,
        &account.profile_dir,
        settings.debug_port,
        &target_url,
        task.close_tab_after_run,
        settings.close_chrome_after_run,
    )
    .await?;

    let scan_result = scrape_feed_loop(db, task, account, &mut session, &cancel_flag, &log).await;

    log(
        log_level::INFO,
        if task.close_tab_after_run {
            "Quét xong → đang đóng tab trình duyệt..."
        } else {
            "Quét xong → giữ tab trình duyệt mở theo cài đặt."
        },
    );
    session.finish().await;

    let (collected, source_title, total_scanned, skipped_seen, skipped_too_old, skipped_author) =
        scan_result?;
    let scan_batch_id = now_timestamp();

    let mut summary = TaskRunSummary {
        scanned: total_scanned,
        saved_new: 0,
        saved_post_ids: Vec::new(),
        skipped_seen,
        skipped_too_old,
        skipped_author,
    };

    for (idx, post) in collected.iter().enumerate() {
        let post_hash = compute_post_hash(&post.post_url, &post.content);
        let inserted_id = db.insert_scraped_post(
            task.id,
            account.id,
            &post_hash,
            &post.post_url,
            &post.post_time,
            &source_title,
            &scan_batch_id,
            &post.author,
            &post.content,
            None,
            "Chờ kiểm tra bằng AI",
            post_status::NEW,
            "",
            "",
        )?;
        if inserted_id > 0 {
            summary.saved_new += 1;
            summary.saved_post_ids.push(inserted_id);
            log(
                log_level::SUCCESS,
                &format!(
                    "[{}/{}] Đã lưu mới: {} ({}) — \"{}\"",
                    idx + 1,
                    collected.len(),
                    if post.author.is_empty() {
                        "Ẩn danh"
                    } else {
                        &post.author
                    },
                    if post.post_time.is_empty() {
                        "không rõ giờ"
                    } else {
                        &post.post_time
                    },
                    snippet(&post.content, timings::SCANNER_SNIPPET_CHARS)
                ),
            );
        } else {
            summary.skipped_seen += 1;
        }
    }

    db.mark_account_run(account.id)?;
    Ok(summary)
}

fn clean_page_title(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    // Bỏ số thông báo đầu tiêu đề kiểu "(3) Tên nhóm | Facebook"
    if s.starts_with('(') {
        if let Some(idx) = s.find(')') {
            let inside = &s[1..idx];
            if !inside.is_empty() && inside.chars().all(|c| c.is_ascii_digit() || c == '+') {
                s = s[idx + 1..].trim().to_string();
            }
        }
    }
    for suffix in [" | Facebook", " - Facebook", " – Facebook"] {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.trim().to_string();
            break;
        }
    }
    if s.eq_ignore_ascii_case("Facebook") {
        String::new()
    } else {
        s
    }
}

async fn scrape_feed_loop<F>(
    db: &Database,
    task: &Task,
    account: &Account,
    session: &mut ChromeSession,
    cancel_flag: &Arc<AtomicBool>,
    log: &F,
) -> Result<(Vec<ExtractedPost>, String, usize, usize, usize, usize)>
where
    F: Fn(&str, &str),
{
    // Kiểm tra đăng nhập / checkpoint và danh tính c_user
    let (page_url, page_title) =
        ensure_facebook_logged_in(session, &account.shortcut_name).await?;
    verify_facebook_account_identity(db, session, account).await?;
    let source_title = clean_page_title(&page_title);
    log(
        log_level::INFO,
        &format!("Đã vào trang: \"{}\" ({})", page_title, page_url),
    );

    // Chờ Facebook tải xong danh sách bài viết trong feed (tối đa 10 giây)
    for wait_i in 0..timings::SCANNER_FEED_WAIT_ATTEMPTS {
        let count = session
            .eval_json(
                "(() => { const f = document.querySelector('div[role=\"feed\"]'); return f ? f.children.length : document.querySelectorAll('div[role=\"article\"]').length; })()",
            )
            .await
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if count > 1 {
            log(
                log_level::INFO,
                &format!(
                    "Facebook đã hiển thị {} phần tử trong feed, bắt đầu quét...",
                    count
                ),
            );
            break;
        }
        if wait_i == 0 {
            log(
                log_level::INFO,
                "Đang chờ Facebook tải danh sách bài viết...",
            );
        }
        tokio::time::sleep(Duration::from_millis(timings::SCANNER_FEED_WAIT_MS)).await;
    }

    let max_age_min = task.time_window_minutes.max(0);
    if max_age_min > 0 {
        log(
            log_level::INFO,
            &format!(
                "Chế độ lọc theo thời gian: chỉ lấy bài đăng trong {} gần đây (tối đa {} bài mới).",
                format_time_window(max_age_min),
                task.max_posts
            ),
        );
    }

    let author_patterns = prepare_author_patterns(&task.author_filter_names);
    let author_filter_active = (task.author_filter_mode == author_filter::INCLUDE
        || task.author_filter_mode == author_filter::EXCLUDE)
        && !author_patterns.is_empty();
    if author_filter_active {
        let mode_label = if task.author_filter_mode == author_filter::INCLUDE {
            "chỉ lấy bài của tác giả"
        } else {
            "loại trừ bài của tác giả"
        };
        log(
            log_level::INFO,
            &format!(
                "Chế độ lọc tác giả ({}): {}",
                mode_label,
                task.author_filter_names.join(", ")
            ),
        );
    }

    let mut collected: Vec<ExtractedPost> = Vec::new();
    let mut seen_in_session: HashSet<String> = HashSet::new();
    let mut seen_missing_url: HashSet<String> = HashSet::new();
    let mut skipped_seen: usize = 0;
    let mut skipped_too_old: usize = 0;
    let mut skipped_author: usize = 0;
    let mut total_scanned: usize = 0;
    let mut empty_dom_scrolls = 0;
    let mut old_only_rounds = 0;
    let mut seen_only_rounds = 0;
    let mut round = 0;

    while (collected.len() as i32) < task.max_posts
        && empty_dom_scrolls < timings::SCANNER_MAX_EMPTY_SCROLLS
        && round < timings::SCANNER_MAX_ROUNDS
    {
        if cancel_flag.load(Ordering::Relaxed) {
            log(log_level::WARN, "Đã nhận lệnh dừng từ người dùng.");
            break;
        }

        round += 1;

        // Bước 1: Bấm tất cả nút "Xem thêm" / "See more" (tối đa 2 lượt)
        let mut total_expanded = 0u64;
        for pass in 0..timings::SCANNER_EXPAND_PASSES {
            let expanded = session
                .eval_json(EXPAND_SEE_MORE_JS)
                .await
                .ok()
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            total_expanded += expanded;
            if expanded > 0 {
                let wait_ms = if pass == 0 {
                    timings::SCANNER_EXPAND_CLICK_WAIT_MS
                } else {
                    timings::SCANNER_EXPAND_RETRY_WAIT_MS
                };
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            } else {
                break;
            }
        }
        if total_expanded > 0 {
            log(
                log_level::INFO,
                &format!(
                    "Vòng {}: đã bấm mở {} nút 'Xem thêm'.",
                    round, total_expanded
                ),
            );
        }

        // Bước 1.5: Di chuột thật qua CDP lên các link thời gian bị Facebook ẩn (?__cft__ / #)
        // đang nằm trong hoặc sát viewport để Facebook bung permalink thật (/groups/.../posts/<id>/)
        let orig_scroll_y = session
            .eval_json(&format!(
                "(() => {{ window.__cmHoverRound = {}; return window.scrollY || 0; }})()",
                round
            ))
            .await
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let mut hydrated_count = 0usize;
        let mut hover_did_scroll = false;
        for _ in 0..timings::SCANNER_MAX_HOVER_PER_ROUND {
            let pt = match session.eval_json(PREPARE_NEXT_UNHYDRATED_LINK_JS).await {
                Ok(v) if !v.is_null() => v,
                _ => break,
            };
            let (Some(x), Some(y)) = (
                pt.get("x").and_then(|v| v.as_f64()),
                pt.get("y").and_then(|v| v.as_f64()),
            ) else {
                break;
            };
            if pt.get("scrolled").and_then(|v| v.as_bool()).unwrap_or(false) {
                hover_did_scroll = true;
            }
            if session.hover_point(x, y).await.is_ok() {
                hydrated_count += 1;
                tokio::time::sleep(Duration::from_millis(timings::SCANNER_HOVER_WAIT_MS)).await;
            }
        }
        if hydrated_count > 0 {
            let _ = session.hover_point(0.0, 0.0).await;
            tokio::time::sleep(Duration::from_millis(timings::SCANNER_HOVER_CLEAR_MS)).await;
        }
        if hover_did_scroll {
            let _ = session
                .eval_json(&format!(
                    "window.scrollTo({{ top: {}, behavior: 'instant' }})",
                    orig_scroll_y
                ))
                .await;
            tokio::time::sleep(Duration::from_millis(timings::SCANNER_HOVER_SCROLL_MS)).await;
        }

        // Bước 2: Đọc toàn bộ bài viết sau khi đã mở rộng
        let val = session.eval_json(EXTRACT_POSTS_JS).await?;
        let batch: ExtractBatchResult = match serde_json::from_value(val) {
            Ok(b) => b,
            Err(e) => {
                log(
                    log_level::ERROR,
                    &format!("Lỗi giải mã dữ liệu bài viết từ DOM: {}", e),
                );
                empty_dom_scrolls += 1;
                continue;
            }
        };

        let now = Local::now();
        let mut round_new_dom = 0usize;
        let mut round_added = 0usize;
        let mut round_seen_db = 0usize;
        let mut round_too_old = 0usize;
        let mut round_skipped_author = 0usize;
        let mut round_missing_url = 0usize;
        let mut round_missing_time = 0usize;

        for mut p in batch.posts {
            p.content = clean_post_content(&p.content);
            if p.content.chars().count() < timings::SCANNER_MIN_CONTENT_LEN {
                continue;
            }
            if p.post_url.trim().is_empty() {
                // Bài nằm dưới viewport chưa cuộn tới → chưa coi là thiếu link, đợi vòng sau cuộn tới
                if !p.in_or_above_viewport {
                    continue;
                }
                let ch = compute_content_hash(&p.content);
                if ch.is_empty() || seen_missing_url.insert(ch) {
                    round_missing_url += 1;
                }
                continue;
            }
            if p.post_time.trim().is_empty() {
                round_missing_time += 1;
                continue;
            }

            let post_hash = compute_post_hash(&p.post_url, &p.content);
            if !seen_in_session.insert(post_hash) {
                continue;
            }

            round_new_dom += 1;
            total_scanned += 1;

            if max_age_min > 0 {
                match parse_post_age_minutes(&p.post_time, now) {
                    Some(age) if age <= max_age_min as i64 => {}
                    Some(_) | None => {
                        skipped_too_old += 1;
                        round_too_old += 1;
                        continue;
                    }
                }
            }

            if author_filter_active
                && !matches_author_filter(&p.author, &task.author_filter_mode, &author_patterns)
            {
                skipped_author += 1;
                round_skipped_author += 1;
                continue;
            }

            if db.is_post_duplicate(task.id, account.id, &p.post_url, &p.content)? {
                skipped_seen += 1;
                round_seen_db += 1;
                continue;
            }

            collected.push(p);
            round_added += 1;
            if (collected.len() as i32) >= task.max_posts {
                break;
            }
        }

        let extra_author = if round_skipped_author > 0 {
            format!(", lọc tác giả {}", round_skipped_author)
        } else {
            String::new()
        };
        let extra_missing = if round_missing_url > 0 || round_missing_time > 0 {
            format!(
                ", thiếu link {}, thiếu giờ {}",
                round_missing_url, round_missing_time
            )
        } else {
            String::new()
        };
        log(
            log_level::INFO,
            &format!(
                "Vòng {}: {} khung bài → +{} bài mới, {} trùng, {} ngoài thời gian{}{} (tổng mới {}/{})",
                round,
                batch.article_count,
                round_added,
                round_seen_db,
                round_too_old,
                extra_author,
                extra_missing,
                collected.len(),
                task.max_posts
            ),
        );

        if round_new_dom == 0 {
            empty_dom_scrolls += 1;
            if batch.article_count == 0 && round == 1 {
                log(
                    log_level::WARN,
                    &format!(
                        "Không thấy khung bài viết tại '{}' (title: '{}'). Kiểm tra xem tài khoản đã tham gia nhóm / có quyền xem trang này chưa.",
                        batch.url, batch.title
                    ),
                );
            }
        } else {
            empty_dom_scrolls = 0;
        }

        if max_age_min > 0 {
            if round_added == 0
                && round_seen_db == 0
                && round_skipped_author == 0
                && round_too_old > 0
            {
                old_only_rounds += 1;
            } else if round_added > 0 || round_seen_db > 0 || round_skipped_author > 0 {
                old_only_rounds = 0;
            }
            if old_only_rounds >= timings::SCANNER_EARLY_STOP_ROUNDS {
                log(
                    log_level::INFO,
                    &format!(
                        "{} vòng liên tiếp chỉ gặp bài cũ hơn {} → dừng cuộn sớm.",
                        timings::SCANNER_EARLY_STOP_ROUNDS,
                        format_time_window(max_age_min)
                    ),
                );
                break;
            }
        } else {
            if round_added == 0 && round_seen_db > 0 {
                seen_only_rounds += 1;
            } else if round_added > 0 {
                seen_only_rounds = 0;
            }
            if seen_only_rounds >= timings::SCANNER_EARLY_STOP_ROUNDS {
                log(
                    log_level::INFO,
                    &format!(
                        "{} vòng liên tiếp chỉ gặp bài đã quét trước đó → dừng cuộn sớm.",
                        timings::SCANNER_EARLY_STOP_ROUNDS
                    ),
                );
                break;
            }
        }

        if (collected.len() as i32) >= task.max_posts {
            break;
        }

        let scroll_px = rand::thread_rng()
            .gen_range(timings::SCANNER_SCROLL_MIN_PX..=timings::SCANNER_SCROLL_MAX_PX);
        let _ = session
            .eval_json(&format!(
                "window.scrollBy({{ top: {}, behavior: 'smooth' }})",
                scroll_px
            ))
            .await;

        tokio::time::sleep(random_delay(task.delay_min_sec, task.delay_max_sec)).await;
    }

    Ok((
        collected,
        source_title,
        total_scanned,
        skipped_seen,
        skipped_too_old,
        skipped_author,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matches_author_filter_modes() {
        let patterns = prepare_author_patterns(&[
            "Nguyễn Văn A".to_string(),
            "Trung tâm XYZ".to_string(),
        ]);

        // Mode "all": luôn giữ lại
        assert!(matches_author_filter("Bất Kỳ Ai", author_filter::ALL, &patterns));
        assert!(matches_author_filter("", author_filter::ALL, &patterns));

        // Mode "include": chỉ giữ tác giả khớp (không phân biệt dấu / hoa thường)
        assert!(matches_author_filter("nguyen van a", author_filter::INCLUDE, &patterns));
        assert!(matches_author_filter("Nguyễn Văn A (Admin)", author_filter::INCLUDE, &patterns));
        assert!(matches_author_filter("TRUNG TÂM XYZ", author_filter::INCLUDE, &patterns));
        assert!(!matches_author_filter("Trần Thị B", author_filter::INCLUDE, &patterns));
        assert!(!matches_author_filter("", author_filter::INCLUDE, &patterns));

        // Mode "exclude": loại trừ tác giả khớp, giữ lại phần còn lại
        assert!(!matches_author_filter("nguyen van a", author_filter::EXCLUDE, &patterns));
        assert!(!matches_author_filter("Trung tâm XYZ", author_filter::EXCLUDE, &patterns));
        assert!(matches_author_filter("Trần Thị B", author_filter::EXCLUDE, &patterns));
        assert!(matches_author_filter("", author_filter::EXCLUDE, &patterns));

        // Danh sách rỗng -> luôn giữ lại
        assert!(matches_author_filter("Bất Kỳ Ai", author_filter::INCLUDE, &[]));
        assert!(matches_author_filter("Bất Kỳ Ai", author_filter::EXCLUDE, &[]));
    }
}

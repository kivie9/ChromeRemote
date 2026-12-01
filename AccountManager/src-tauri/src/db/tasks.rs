use anyhow::{Context, Result};
use chrono::Local;
use rusqlite::{params, OptionalExtension, Row};
use std::collections::HashMap;

use crate::constants::{author_filter, defaults};
use crate::matcher::normalize_vietnamese;

use super::models::{AuthorSuggestion, Task, TaskUpsert};
use super::Database;

const TASK_SELECT_SQL: &str =
    "SELECT t.id, t.name, t.account_id, a.shortcut_name, a.theme_color,
            t.target_url, t.rule_id, r.name, t.schedule_time, t.schedule_enabled,
            t.mode, t.max_posts, t.time_window_minutes, t.max_replies_per_day,
            t.delay_min_sec, t.delay_max_sec,
            t.reply_delay_min_sec, t.reply_delay_max_sec,
            t.close_tab_after_run, t.like_before_comment,
            t.author_filter_mode, t.author_filter_names,
            t.last_run_at, t.last_status
     FROM tasks t
     JOIN accounts a ON a.id = t.account_id
     JOIN rules r ON r.id = t.rule_id";

fn sanitize_author_mode(mode: &str) -> &'static str {
    match mode.trim() {
        author_filter::INCLUDE => author_filter::INCLUDE,
        author_filter::EXCLUDE => author_filter::EXCLUDE,
        _ => author_filter::ALL,
    }
}

fn sanitize_author_names(names: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for raw in names {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = normalize_vietnamese(trimmed);
        if key.is_empty() {
            continue;
        }
        if seen.insert(key) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn map_task_row(r: &Row) -> rusqlite::Result<Task> {
    let raw_mode: String = r.get(20)?;
    let raw_names: String = r.get(21)?;
    let author_filter_names: Vec<String> = serde_json::from_str(&raw_names).unwrap_or_default();
    Ok(Task {
        id: r.get(0)?,
        name: r.get(1)?,
        account_id: r.get(2)?,
        account_name: r.get(3)?,
        account_color: r.get(4)?,
        target_url: r.get(5)?,
        rule_id: r.get(6)?,
        rule_name: r.get(7)?,
        schedule_time: r.get(8)?,
        schedule_enabled: r.get::<_, i64>(9)? != 0,
        mode: r.get(10)?,
        max_posts: r.get(11)?,
        time_window_minutes: r.get(12)?,
        max_replies_per_day: r.get(13)?,
        delay_min_sec: r.get(14)?,
        delay_max_sec: r.get(15)?,
        reply_delay_min_sec: r.get(16)?,
        reply_delay_max_sec: r.get(17)?,
        close_tab_after_run: r.get::<_, i64>(18)? != 0,
        like_before_comment: r.get::<_, i64>(19)? != 0,
        author_filter_mode: sanitize_author_mode(&raw_mode).to_string(),
        author_filter_names,
        last_run_at: r.get(22)?,
        last_status: r.get(23)?,
    })
}

impl Database {
    pub fn list_tasks(&self) -> Result<Vec<Task>> {
        let conn = self.lock_conn()?;
        let sql = format!("{} ORDER BY t.id DESC", TASK_SELECT_SQL);
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map([], map_task_row)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_task(&self, id: i64) -> Result<Task> {
        let conn = self.lock_conn()?;
        let sql = format!("{} WHERE t.id = ?1", TASK_SELECT_SQL);
        conn.query_row(&sql, [id], map_task_row)
            .optional()?
            .with_context(|| format!("Không tìm thấy nhiệm vụ ID {}", id))
    }

    pub fn upsert_task(&self, input: &TaskUpsert) -> Result<i64> {
        if input.schedule_enabled {
            if let Err(err) = crate::schedule::parse_schedule(&input.schedule_time) {
                anyhow::bail!(err);
            }
        }
        let conn = self.lock_conn()?;
        let author_mode = sanitize_author_mode(&input.author_filter_mode);
        let author_names = sanitize_author_names(&input.author_filter_names);
        let author_names_json = serde_json::to_string(&author_names)?;

        // Lưu lại các tên tác giả đã nhập để gợi ý cho các lần sau
        if !author_names.is_empty() {
            let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            let mut save_stmt = conn.prepare(
                "INSERT INTO saved_authors (name, last_used_at)
                 VALUES (?1, ?2)
                 ON CONFLICT(name) DO UPDATE SET last_used_at = excluded.last_used_at",
            )?;
            for author in &author_names {
                let _ = save_stmt.execute(params![author, now]);
            }
        }

        let reply_delay_min = input.reply_delay_min_sec.max(1);
        let reply_delay_max = input.reply_delay_max_sec.max(reply_delay_min);

        if let Some(id) = input.id {
            conn.execute(
                "UPDATE tasks SET name=?1, account_id=?2, target_url=?3, rule_id=?4,
                 schedule_time=?5, schedule_enabled=?6, mode=?7, max_posts=?8,
                 time_window_minutes=?9, max_replies_per_day=?10, delay_min_sec=?11,
                 delay_max_sec=?12, reply_delay_min_sec=?13, reply_delay_max_sec=?14,
                 close_tab_after_run=?15, like_before_comment=?16,
                 author_filter_mode=?17, author_filter_names=?18
                 WHERE id=?19",
                params![
                    input.name,
                    input.account_id,
                    input.target_url,
                    input.rule_id,
                    input.schedule_time,
                    if input.schedule_enabled { 1 } else { 0 },
                    input.mode,
                    input.max_posts,
                    input.time_window_minutes.max(0),
                    input.max_replies_per_day,
                    input.delay_min_sec,
                    input.delay_max_sec,
                    reply_delay_min,
                    reply_delay_max,
                    if input.close_tab_after_run { 1 } else { 0 },
                    if input.like_before_comment { 1 } else { 0 },
                    author_mode,
                    author_names_json,
                    id
                ],
            )?;
            Ok(id)
        } else {
            conn.execute(
                "INSERT INTO tasks (name, account_id, target_url, rule_id, schedule_time,
                 schedule_enabled, mode, max_posts, time_window_minutes, max_replies_per_day,
                 delay_min_sec, delay_max_sec, reply_delay_min_sec, reply_delay_max_sec,
                 close_tab_after_run, like_before_comment,
                 author_filter_mode, author_filter_names)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
                params![
                    input.name,
                    input.account_id,
                    input.target_url,
                    input.rule_id,
                    input.schedule_time,
                    if input.schedule_enabled { 1 } else { 0 },
                    input.mode,
                    input.max_posts,
                    input.time_window_minutes.max(0),
                    input.max_replies_per_day,
                    input.delay_min_sec,
                    input.delay_max_sec,
                    reply_delay_min,
                    reply_delay_max,
                    if input.close_tab_after_run { 1 } else { 0 },
                    if input.like_before_comment { 1 } else { 0 },
                    author_mode,
                    author_names_json
                ],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }

    pub fn delete_task(&self, id: i64) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn list_author_suggestions(&self) -> Result<Vec<AuthorSuggestion>> {
        let conn = self.lock_conn()?;

        // 1. Tác giả đã từng nhập & lưu
        let saved: Vec<String> = {
            let mut stmt =
                conn.prepare("SELECT name FROM saved_authors ORDER BY last_used_at DESC, name ASC")?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };

        // 2. Tác giả từ danh sách bài viết đã cào về
        let scraped: Vec<(String, i64)> = {
            let mut stmt = conn.prepare(
                "SELECT TRIM(author) AS a, COUNT(*) AS cnt
                 FROM scraped_posts
                 WHERE TRIM(author) != ''
                 GROUP BY TRIM(author)
                 ORDER BY cnt DESC, a ASC
                 LIMIT ?1",
            )?;
            let rows = stmt
                .query_map([defaults::AUTHOR_SUGGESTIONS_LIMIT], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };

        // Gộp trùng theo tên chuẩn hóa không dấu, ưu tiên giữ tên người dùng đã lưu
        struct Entry {
            name: String,
            is_saved: bool,
            saved_rank: usize,
            post_count: i64,
        }

        let mut merged: HashMap<String, Entry> = HashMap::new();

        for (idx, name) in saved.into_iter().enumerate() {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = normalize_vietnamese(trimmed);
            if key.is_empty() {
                continue;
            }
            merged.entry(key).or_insert(Entry {
                name: trimmed.to_string(),
                is_saved: true,
                saved_rank: idx,
                post_count: 0,
            });
        }

        for (name, cnt) in scraped {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = normalize_vietnamese(trimmed);
            if key.is_empty() {
                continue;
            }
            if let Some(entry) = merged.get_mut(&key) {
                entry.post_count += cnt;
            } else {
                merged.insert(
                    key,
                    Entry {
                        name: trimmed.to_string(),
                        is_saved: false,
                        saved_rank: usize::MAX,
                        post_count: cnt,
                    },
                );
            }
        }

        let mut items: Vec<Entry> = merged.into_values().collect();
        items.sort_by(|a, b| {
            b.is_saved
                .cmp(&a.is_saved)
                .then_with(|| a.saved_rank.cmp(&b.saved_rank))
                .then_with(|| b.post_count.cmp(&a.post_count))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        Ok(items
            .into_iter()
            .map(|e| {
                let source = match (e.is_saved, e.post_count > 0) {
                    (true, true) => author_filter::SOURCE_BOTH,
                    (true, false) => author_filter::SOURCE_SAVED,
                    _ => author_filter::SOURCE_SCRAPED,
                };
                AuthorSuggestion {
                    name: e.name,
                    source: source.to_string(),
                    post_count: e.post_count,
                }
            })
            .collect())
    }

    pub fn delete_saved_author(&self, name: &str) -> Result<()> {
        let conn = self.lock_conn()?;
        let target = normalize_vietnamese(name);
        if target.is_empty() {
            return Ok(());
        }
        // Xóa theo khớp chính xác trước, sau đó xóa mọi biến thể cùng tên chuẩn hóa
        conn.execute("DELETE FROM saved_authors WHERE name = ?1", [name.trim()])?;
        let remaining: Vec<String> = {
            let mut stmt = conn.prepare("SELECT name FROM saved_authors")?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        for existing in remaining {
            if normalize_vietnamese(&existing) == target {
                let _ = conn.execute("DELETE FROM saved_authors WHERE name = ?1", [&existing]);
            }
        }
        Ok(())
    }

    pub fn update_task_status(&self, id: i64, status: &str, update_last_run: bool) -> Result<()> {
        let conn = self.lock_conn()?;
        if update_last_run {
            let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            conn.execute(
                "UPDATE tasks SET last_status = ?1, last_run_at = ?2 WHERE id = ?3",
                params![status, now, id],
            )?;
        } else {
            conn.execute(
                "UPDATE tasks SET last_status = ?1 WHERE id = ?2",
                params![status, id],
            )?;
        }
        Ok(())
    }
}

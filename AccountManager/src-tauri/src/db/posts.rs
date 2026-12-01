use anyhow::{Context, Result};
use rusqlite::{params, OptionalExtension, Row};

use crate::constants::post_status;
use crate::utils::{now_timestamp, truncate_chars};

use super::models::ScrapedPost;
use super::post_hash::{compute_content_hash, compute_post_hash, extract_canonical_post_key};
use super::{sql_placeholders, Database};

const POST_SELECT_SQL: &str =
    "SELECT sp.id, sp.task_id, t.name, t.target_url, sp.source_title,
            sp.account_id, a.shortcut_name, a.theme_color,
            t.rule_id, COALESCE(tr.name, ''),
            sp.post_hash, sp.post_url, sp.post_time, sp.author, sp.content,
            sp.matched_rule_id, COALESCE(mr.name, ''),
            sp.match_reason, sp.status, sp.reply_text, sp.error_message,
            sp.scan_batch_id, sp.created_at, sp.replied_at
     FROM scraped_posts sp
     JOIN tasks t ON t.id = sp.task_id
     JOIN accounts a ON a.id = sp.account_id
     LEFT JOIN rules tr ON tr.id = t.rule_id
     LEFT JOIN rules mr ON mr.id = sp.matched_rule_id";

fn map_post_row(r: &Row) -> rusqlite::Result<ScrapedPost> {
    Ok(ScrapedPost {
        id: r.get(0)?,
        task_id: r.get(1)?,
        task_name: r.get(2)?,
        task_target_url: r.get(3)?,
        source_title: r.get(4)?,
        account_id: r.get(5)?,
        account_name: r.get(6)?,
        account_color: r.get(7)?,
        task_rule_id: r.get(8)?,
        task_rule_name: r.get(9)?,
        post_hash: r.get(10)?,
        post_url: r.get(11)?,
        post_time: r.get(12)?,
        author: r.get(13)?,
        content: r.get(14)?,
        matched_rule_id: r.get(15)?,
        matched_rule_name: r.get(16)?,
        match_reason: r.get(17)?,
        status: r.get(18)?,
        reply_text: r.get(19)?,
        error_message: r.get(20)?,
        scan_batch_id: r.get(21)?,
        created_at: r.get(22)?,
        replied_at: r.get(23)?,
    })
}

impl Database {
    pub fn post_already_seen(&self, account_id: i64, post_hash: &str) -> Result<bool> {
        let conn = self.lock_conn()?;
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM scraped_posts WHERE account_id = ?1 AND post_hash = ?2",
            params![account_id, post_hash],
            |r| r.get(0),
        )?;
        Ok(exists > 0)
    }

    /// Kiểm tra trùng bài viết trong cùng nhiệm vụ (`task_id`) hoặc cùng tài khoản (`account_id`)
    /// trên cả bảng `scraped_posts` lẫn `seen_posts` (nhờ vậy xóa bài trên UI vẫn giữ lịch sử chống trùng).
    pub fn is_post_duplicate(
        &self,
        task_id: i64,
        account_id: i64,
        post_url: &str,
        content: &str,
    ) -> Result<bool> {
        let post_hash = compute_post_hash(post_url, content);
        let post_key = extract_canonical_post_key(post_url);

        let conn = self.lock_conn()?;
        let exists: i64 = conn.query_row(
            "SELECT
                EXISTS(
                    SELECT 1 FROM scraped_posts
                    WHERE (task_id = ?1 OR account_id = ?2)
                      AND (post_hash = ?3 OR (?4 != '' AND post_key = ?4))
                )
                OR
                EXISTS(
                    SELECT 1 FROM seen_posts
                    WHERE (task_id = ?1 OR account_id = ?2)
                      AND (post_hash = ?3 OR (?4 != '' AND post_key = ?4))
                )",
            params![task_id, account_id, post_hash, post_key],
            |r| r.get(0),
        )?;
        Ok(exists > 0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn insert_scraped_post(
        &self,
        task_id: i64,
        account_id: i64,
        post_hash: &str,
        post_url: &str,
        post_time: &str,
        source_title: &str,
        scan_batch_id: &str,
        author: &str,
        content: &str,
        matched_rule_id: Option<i64>,
        match_reason: &str,
        status: &str,
        reply_text: &str,
        error_message: &str,
    ) -> Result<i64> {
        let conn = self.lock_conn()?;
        let now = now_timestamp();
        let batch_id = if scan_batch_id.is_empty() {
            truncate_chars(&now, 16)
        } else {
            scan_batch_id.to_string()
        };
        let post_key = extract_canonical_post_key(post_url);
        let content_hash = compute_content_hash(content);
        let replied_at = if status == post_status::REPLIED {
            Some(now.clone())
        } else {
            None
        };
        let inserted = conn.execute(
            "INSERT OR IGNORE INTO scraped_posts
             (task_id, account_id, post_hash, post_key, content_hash, post_url, post_time, source_title, scan_batch_id,
              author, content, matched_rule_id, match_reason, status, reply_text, error_message, created_at, replied_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                task_id,
                account_id,
                post_hash,
                post_key,
                content_hash,
                post_url,
                post_time,
                source_title,
                batch_id,
                author,
                content,
                matched_rule_id,
                match_reason,
                status,
                reply_text,
                error_message,
                now,
                replied_at
            ],
        )?;
        if inserted == 0 {
            return Ok(0);
        }
        let row_id = conn.last_insert_rowid();
        let _ = conn.execute(
            "INSERT OR IGNORE INTO seen_posts (account_id, task_id, post_hash, post_key, first_seen_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![account_id, task_id, post_hash, post_key, now],
        );
        Ok(row_id)
    }

    pub fn update_post_evaluation(
        &self,
        post_id: i64,
        matched_rule_id: Option<i64>,
        match_reason: &str,
        status: &str,
        reply_text: &str,
    ) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE scraped_posts
             SET matched_rule_id = ?1, match_reason = ?2, status = ?3, reply_text = ?4, error_message = ''
             WHERE id = ?5",
            params![matched_rule_id, match_reason, status, reply_text, post_id],
        )?;
        Ok(())
    }

    pub fn update_post_status(
        &self,
        post_id: i64,
        status: &str,
        reply_text: &str,
        error_message: &str,
    ) -> Result<()> {
        let conn = self.lock_conn()?;
        let replied_at = if status == post_status::REPLIED {
            Some(now_timestamp())
        } else {
            None
        };
        conn.execute(
            "UPDATE scraped_posts SET status = ?1, reply_text = ?2, error_message = ?3,
             replied_at = COALESCE(?4, replied_at) WHERE id = ?5",
            params![status, reply_text, error_message, replied_at, post_id],
        )?;
        Ok(())
    }

    pub fn get_post(&self, post_id: i64) -> Result<ScrapedPost> {
        let conn = self.lock_conn()?;
        let sql = format!("{} WHERE sp.id = ?1", POST_SELECT_SQL);
        conn.query_row(&sql, [post_id], map_post_row)
            .optional()?
            .with_context(|| format!("Không tìm thấy bài viết ID {}", post_id))
    }

    pub fn list_posts(&self, status_filter: Option<&str>, limit: i64) -> Result<Vec<ScrapedPost>> {
        let conn = self.lock_conn()?;
        let sql = if status_filter.is_some() {
            format!("{} WHERE sp.status = ?1 ORDER BY sp.id DESC LIMIT ?2", POST_SELECT_SQL)
        } else {
            format!("{} ORDER BY sp.id DESC LIMIT ?1", POST_SELECT_SQL)
        };

        let mut stmt = conn.prepare(&sql)?;
        let rows = if let Some(st) = status_filter {
            stmt.query_map(params![st, limit], map_post_row)?
                .collect::<std::result::Result<Vec<_>, _>>()?
        } else {
            stmt.query_map(params![limit], map_post_row)?
                .collect::<std::result::Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

    pub fn list_posts_by_ids(&self, ids: &[i64]) -> Result<Vec<ScrapedPost>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let conn = self.lock_conn()?;
        let placeholders = sql_placeholders(ids.len());
        let sql = format!(
            "{} WHERE sp.id IN ({}) ORDER BY sp.id DESC",
            POST_SELECT_SQL, placeholders
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(ids.iter()), map_post_row)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn list_replyable_posts_by_task(&self, task_id: i64) -> Result<Vec<ScrapedPost>> {
        let conn = self.lock_conn()?;
        let sql = format!(
            "{} WHERE sp.task_id = ?1
               AND sp.status IN (?2, ?3)
               AND trim(sp.reply_text) != ''
               AND trim(sp.post_url) != ''
             ORDER BY sp.id ASC",
            POST_SELECT_SQL
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt
            .query_map(
                params![task_id, post_status::PENDING_APPROVAL, post_status::FAILED],
                map_post_row,
            )?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn delete_post(&self, post_id: i64) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM scraped_posts WHERE id = ?1", [post_id])?;
        Ok(())
    }

    pub fn delete_posts_by_ids(&self, ids: &[i64]) -> Result<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        let conn = self.lock_conn()?;
        let placeholders = sql_placeholders(ids.len());
        let sql = format!("DELETE FROM scraped_posts WHERE id IN ({})", placeholders);
        let deleted = conn.execute(&sql, rusqlite::params_from_iter(ids.iter()))?;
        Ok(deleted)
    }

    pub fn clear_posts(&self) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM scraped_posts", [])?;
        conn.execute("DELETE FROM seen_posts", [])?;
        Ok(())
    }
}

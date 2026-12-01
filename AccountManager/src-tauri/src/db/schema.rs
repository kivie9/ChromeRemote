use anyhow::Result;
use chrono::Local;
use rusqlite::params;

use super::post_hash::{compute_content_hash, extract_canonical_post_key};
use super::Database;

impl Database {
    pub(super) fn init_schema(&self) -> Result<()> {
        let mut conn = self.lock_conn()?;
        conn.execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 5000;

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS accounts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                shortcut_name TEXT NOT NULL,
                profile_dir TEXT NOT NULL UNIQUE,
                theme_color TEXT NOT NULL DEFAULT '#1E88E5',
                avatar_index INTEGER NOT NULL DEFAULT 27,
                fb_name TEXT NOT NULL DEFAULT '',
                fb_uid TEXT NOT NULL DEFAULT '',
                note TEXT NOT NULL DEFAULT '',
                enabled INTEGER NOT NULL DEFAULT 1,
                last_run_at TEXT
            );

            CREATE TABLE IF NOT EXISTS rules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                match_mode TEXT NOT NULL DEFAULT 'ai',
                ai_prompt TEXT NOT NULL DEFAULT '',
                ai_generate_reply INTEGER NOT NULL DEFAULT 0,
                must_keywords TEXT NOT NULL DEFAULT '',
                any_keywords TEXT NOT NULL DEFAULT '',
                exclude_keywords TEXT NOT NULL DEFAULT '',
                regex_pattern TEXT NOT NULL DEFAULT '',
                ignore_accents INTEGER NOT NULL DEFAULT 1,
                reply_templates TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                account_id INTEGER NOT NULL,
                target_url TEXT NOT NULL,
                rule_id INTEGER NOT NULL,
                schedule_time TEXT NOT NULL DEFAULT '08:30',
                schedule_enabled INTEGER NOT NULL DEFAULT 0,
                mode TEXT NOT NULL DEFAULT 'dry_run',
                max_posts INTEGER NOT NULL DEFAULT 15,
                time_window_minutes INTEGER NOT NULL DEFAULT 0,
                max_replies_per_day INTEGER NOT NULL DEFAULT 5,
                delay_min_sec INTEGER NOT NULL DEFAULT 3,
                delay_max_sec INTEGER NOT NULL DEFAULT 7,
                reply_delay_min_sec INTEGER NOT NULL DEFAULT 25,
                reply_delay_max_sec INTEGER NOT NULL DEFAULT 60,
                close_tab_after_run INTEGER NOT NULL DEFAULT 1,
                like_before_comment INTEGER NOT NULL DEFAULT 1,
                author_filter_mode TEXT NOT NULL DEFAULT 'all',
                author_filter_names TEXT NOT NULL DEFAULT '[]',
                last_run_at TEXT,
                last_status TEXT NOT NULL DEFAULT 'Chưa chạy',
                FOREIGN KEY(account_id) REFERENCES accounts(id) ON DELETE CASCADE,
                FOREIGN KEY(rule_id) REFERENCES rules(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS saved_authors (
                name TEXT PRIMARY KEY,
                last_used_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS scraped_posts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                task_id INTEGER NOT NULL,
                account_id INTEGER NOT NULL,
                post_hash TEXT NOT NULL,
                post_key TEXT NOT NULL DEFAULT '',
                content_hash TEXT NOT NULL DEFAULT '',
                post_url TEXT NOT NULL DEFAULT '',
                post_time TEXT NOT NULL DEFAULT '',
                source_title TEXT NOT NULL DEFAULT '',
                scan_batch_id TEXT NOT NULL DEFAULT '',
                author TEXT NOT NULL DEFAULT '',
                content TEXT NOT NULL,
                matched_rule_id INTEGER,
                match_reason TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'new',
                reply_text TEXT NOT NULL DEFAULT '',
                error_message TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                replied_at TEXT,
                UNIQUE(account_id, post_hash),
                FOREIGN KEY(task_id) REFERENCES tasks(id) ON DELETE CASCADE,
                FOREIGN KEY(account_id) REFERENCES accounts(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS activity_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                level TEXT NOT NULL,
                task_id INTEGER,
                message TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_activity_logs_id ON activity_logs(id DESC);

            CREATE TABLE IF NOT EXISTS seen_posts (
                account_id INTEGER NOT NULL,
                task_id INTEGER NOT NULL,
                post_hash TEXT NOT NULL,
                post_key TEXT NOT NULL DEFAULT '',
                first_seen_at TEXT NOT NULL,
                PRIMARY KEY (account_id, post_hash)
            );
            "#,
        )?;

        // Migration an toàn cho DB cũ chưa có cột mới
        let migrations = [
            "ALTER TABLE accounts ADD COLUMN fb_uid TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE rules ADD COLUMN match_mode TEXT NOT NULL DEFAULT 'keyword'",
            "ALTER TABLE rules ADD COLUMN ai_prompt TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE rules ADD COLUMN ai_generate_reply INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE tasks ADD COLUMN close_tab_after_run INTEGER NOT NULL DEFAULT 1",
            "ALTER TABLE tasks ADD COLUMN like_before_comment INTEGER NOT NULL DEFAULT 1",
            "ALTER TABLE tasks ADD COLUMN time_window_minutes INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE tasks ADD COLUMN author_filter_mode TEXT NOT NULL DEFAULT 'all'",
            "ALTER TABLE tasks ADD COLUMN author_filter_names TEXT NOT NULL DEFAULT '[]'",
            "ALTER TABLE tasks ADD COLUMN reply_delay_min_sec INTEGER NOT NULL DEFAULT 25",
            "ALTER TABLE tasks ADD COLUMN reply_delay_max_sec INTEGER NOT NULL DEFAULT 60",
            "ALTER TABLE scraped_posts ADD COLUMN post_time TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE scraped_posts ADD COLUMN post_key TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE scraped_posts ADD COLUMN content_hash TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE scraped_posts ADD COLUMN source_title TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE scraped_posts ADD COLUMN scan_batch_id TEXT NOT NULL DEFAULT ''",
        ];
        for sql in migrations {
            let _ = conn.execute(sql, []);
        }

        // Indexes phục vụ check trùng, lọc theo trạng thái, phân nhóm theo nhiệm vụ/đợt quét và đếm bình luận theo ngày
        conn.execute_batch(
            r#"
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_post_hash ON scraped_posts(post_hash);
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_post_key ON scraped_posts(post_key);
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_content_hash ON scraped_posts(content_hash);
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_status_id ON scraped_posts(status, id DESC);
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_task_id ON scraped_posts(task_id, id DESC);
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_batch ON scraped_posts(scan_batch_id, task_id);
            CREATE INDEX IF NOT EXISTS idx_scraped_posts_account_status_replied
                ON scraped_posts(account_id, status, replied_at);
            CREATE INDEX IF NOT EXISTS idx_seen_posts_task_key ON seen_posts(task_id, post_key);
            CREATE INDEX IF NOT EXISTS idx_seen_posts_account_key ON seen_posts(account_id, post_key);
            "#,
        )?;

        // Backfill scan_batch_id theo phút tạo bài cho dữ liệu cũ
        let _ = conn.execute(
            "UPDATE scraped_posts SET scan_batch_id = substr(created_at, 1, 16) WHERE scan_batch_id = ''",
            [],
        );

        // Backfill post_key và content_hash trong 1 transaction cho các bài viết cũ
        let to_backfill: Vec<(i64, String, String)> = {
            let mut stmt = conn.prepare(
                "SELECT id, post_url, content FROM scraped_posts WHERE post_key = '' OR content_hash = ''",
            )?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };
        if !to_backfill.is_empty() {
            let tx = conn.transaction()?;
            {
                let mut update_stmt = tx.prepare(
                    "UPDATE scraped_posts SET post_key = ?1, content_hash = ?2 WHERE id = ?3",
                )?;
                for (id, post_url, content) in to_backfill {
                    let pk = extract_canonical_post_key(&post_url);
                    let ch = compute_content_hash(&content);
                    update_stmt.execute(params![pk, ch, id])?;
                }
            }
            tx.commit()?;
        }

        // Backfill seen_posts từ các bài viết đã có trong scraped_posts
        let _ = conn.execute(
            "INSERT OR IGNORE INTO seen_posts (account_id, task_id, post_hash, post_key, first_seen_at)
             SELECT account_id, task_id, post_hash, post_key, created_at FROM scraped_posts",
            [],
        );

        // Tạo 1 quy tắc mẫu lần đầu nếu bảng rules đang trống
        let rule_count: i64 = conn.query_row("SELECT COUNT(*) FROM rules", [], |r| r.get(0))?;
        if rule_count == 0 {
            let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            let templates = serde_json::to_string(&vec![
                "{Chào bạn|Bạn ơi}, mình thấy nhiều bạn hay ôn ở trung tâm này khá ổn, bạn nhắn tin mình chia sẻ thêm kinh nghiệm nhé!",
                "{Chào bạn|Mình thấy bạn đang tìm chỗ ôn thi}, bạn thử tham khảo lộ trình bên mình xem sao nhé, học bám sát đề lắm ạ.",
            ])?;
            conn.execute(
                "INSERT INTO rules (name, description, match_mode, ai_prompt, ai_generate_reply, must_keywords, any_keywords, exclude_keywords, regex_pattern, ignore_accents, reply_templates, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    "Hỏi nơi ôn thi (Mẫu AI)",
                    "Dùng AI đọc hiểu ngữ cảnh bài viết hỏi địa chỉ / trung tâm ôn thi",
                    "ai",
                    "Bài viết có nội dung đang hỏi tìm chỗ ôn thi, trung tâm luyện thi, lớp học thêm hoặc xin review nơi học (kể cả viết tắt, không dấu hoặc diễn đạt gián tiếp). KHÔNG khớp nếu là bài quảng cáo khóa học, tuyển dụng giáo viên hoặc thanh lý tài liệu.",
                    1,
                    "ôn thi",
                    "ở đâu, chỗ nào, nơi nào, trung tâm nào, xin review, giới thiệu",
                    "tuyển dụng, thanh lý, bán tài liệu",
                    "",
                    1,
                    templates,
                    now
                ],
            )?;
        }

        Ok(())
    }
}

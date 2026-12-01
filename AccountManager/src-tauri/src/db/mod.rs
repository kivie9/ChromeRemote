mod accounts;
mod logs;
pub mod models;
pub mod post_hash;
mod posts;
mod rules;
mod schema;
mod settings;
mod stats;
mod tasks;

use anyhow::{anyhow, Context, Result};
use rusqlite::Connection;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

pub use models::{
    Account, AccountStat, ActivityLog, AppSettings, AuthorSuggestion, DailyStat, DashboardSummary,
    GroupStat, Rule, RuleUpsert, ScrapedPost, Task, TaskUpsert, TelegramConfig,
};
pub use post_hash::{
    clean_post_content, compute_content_hash, compute_post_hash, extract_canonical_post_key,
    strip_zero_width,
};

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("Không thể mở SQLite tại {}", path.display()))?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory().context("Không thể mở SQLite in-memory")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        Ok(db)
    }

    pub(super) fn lock_conn(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| anyhow!("Lỗi khóa kết nối cơ sở dữ liệu (mutex poisoned)"))
    }
}

pub(super) fn sql_placeholders(count: usize) -> String {
    vec!["?"; count].join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::CsvProfile;

    #[test]
    fn test_clean_post_content_strips_see_more_and_see_less() {
        assert_eq!(
            clean_post_content("Xin chào mọi người...\nXem thêm"),
            "Xin chào mọi người"
        );
        assert_eq!(
            clean_post_content("Nội dung bài viết đầy đủ.\nẨn bớt"),
            "Nội dung bài viết đầy đủ."
        );
        assert_eq!(
            clean_post_content("Hello world … See more"),
            "Hello world"
        );
        assert_eq!(
            clean_post_content("Full text here  See less "),
            "Full text here"
        );
        assert_eq!(
            clean_post_content("Bài viết có chữ xem thêm ở giữa nhưng kết thúc bình thường."),
            "Bài viết có chữ xem thêm ở giữa nhưng kết thúc bình thường."
        );
    }

    #[test]
    fn test_canonical_post_key_and_dedup() {
        let k1 =
            extract_canonical_post_key("https://www.facebook.com/groups/onthi/posts/123456789/");
        let k2 = extract_canonical_post_key(
            "https://www.facebook.com/groups/onthi/permalink/123456789/?__cft__[0]=abc",
        );
        let k3 =
            extract_canonical_post_key("https://www.facebook.com/photo/?fbid=99&set=gm.123456789");
        assert_eq!(k1, "fb_post:123456789");
        assert_eq!(k1, k2);
        assert_eq!(k1, k3);
    }

    #[test]
    fn test_db_lifecycle_and_dedup() {
        let db = Database::open_in_memory().expect("open in-memory db");

        let rules = db.list_rules().expect("default rule");
        assert_eq!(rules.len(), 1);
        let rule = db.get_rule(rules[0].id).expect("get_rule direct");
        assert_eq!(rule.name, rules[0].name);

        db.sync_profiles(&[CsvProfile {
            shortcut_name: "01-test".into(),
            profile_dir: "Default".into(),
            theme_color: "#1E88E5".into(),
            avatar_index: 27,
        }])
        .unwrap();

        let accounts = db.list_accounts().unwrap();
        assert_eq!(accounts.len(), 1);
        let acc = db.get_account(accounts[0].id).expect("get_account direct");
        assert_eq!(acc.shortcut_name, "01-test");
        assert_eq!(acc.fb_uid, "");

        db.update_account_fb_uid(acc.id, "1000123456789").unwrap();
        let acc_with_uid = db.get_account(acc.id).unwrap();
        assert_eq!(acc_with_uid.fb_uid, "1000123456789");

        let task_id = db
            .upsert_task(&TaskUpsert {
                id: None,
                name: "Quét page test".into(),
                account_id: accounts[0].id,
                target_url: "https://facebook.com/example".into(),
                rule_id: rules[0].id,
                schedule_time: "09:00".into(),
                schedule_enabled: true,
                mode: "dry_run".into(),
                max_posts: 10,
                time_window_minutes: 120,
                max_replies_per_day: 5,
                delay_min_sec: 2,
                delay_max_sec: 5,
                reply_delay_min_sec: 25,
                reply_delay_max_sec: 60,
                close_tab_after_run: true,
                like_before_comment: true,
                author_filter_mode: "exclude".into(),
                author_filter_names: vec!["Spam Page".into(), "Nguyễn Văn A".into()],
            })
            .unwrap();

        let saved_task = db.get_task(task_id).unwrap();
        assert_eq!(saved_task.time_window_minutes, 120);
        assert_eq!(saved_task.reply_delay_min_sec, 25);
        assert_eq!(saved_task.reply_delay_max_sec, 60);
        assert_eq!(saved_task.author_filter_mode, "exclude");
        assert_eq!(
            saved_task.author_filter_names,
            vec!["Spam Page".to_string(), "Nguyễn Văn A".to_string()]
        );

        let hash = compute_post_hash(
            "https://www.facebook.com/groups/abc/posts/123/",
            "Hỏi nơi ôn thi",
        );
        assert!(!db.post_already_seen(accounts[0].id, &hash).unwrap());
        assert!(!db
            .is_post_duplicate(
                task_id,
                accounts[0].id,
                "https://www.facebook.com/groups/abc/posts/123/",
                "Hỏi nơi ôn thi"
            )
            .unwrap());
        let post_id = db
            .insert_scraped_post(
                task_id,
                accounts[0].id,
                &hash,
                "https://www.facebook.com/groups/abc/posts/123/",
                "2 giờ trước",
                "Nhóm Ôn Thi ABC",
                "2026-11-30 10:15:00",
                "Nguyễn Văn A",
                "Hỏi nơi ôn thi",
                Some(rules[0].id),
                "Khớp",
                "replied",
                "Chào bạn",
                "",
            )
            .unwrap();
        assert!(post_id > 0);
        // Chèn trùng (account_id, post_hash) phải trả về 0, không trả về ID bài cũ
        let dup_insert_id = db
            .insert_scraped_post(
                task_id,
                accounts[0].id,
                &hash,
                "https://www.facebook.com/groups/abc/posts/123/",
                "2 giờ trước",
                "Nhóm Ôn Thi ABC",
                "2026-11-30 10:15:00",
                "Nguyễn Văn A",
                "Hỏi nơi ôn thi",
                Some(rules[0].id),
                "Khớp",
                "new",
                "",
                "",
            )
            .unwrap();
        assert_eq!(dup_insert_id, 0);

        let fetched_post = db.get_post(post_id).expect("get_post direct");
        assert_eq!(fetched_post.author, "Nguyễn Văn A");
        assert_eq!(fetched_post.source_title, "Nhóm Ôn Thi ABC");
        assert_eq!(fetched_post.scan_batch_id, "2026-11-30 10:15:00");
        assert_eq!(fetched_post.matched_rule_name, rules[0].name);
        assert_eq!(fetched_post.task_rule_name, rules[0].name);
        assert_eq!(fetched_post.task_target_url, "https://facebook.com/example");

        // Kiểm tra gợi ý tác giả (gộp từ saved_authors và scraped_posts)
        let suggestions = db.list_author_suggestions().unwrap();
        let a_entry = suggestions
            .iter()
            .find(|s| s.name == "Nguyễn Văn A")
            .expect("Nguyễn Văn A phải có trong gợi ý");
        assert_eq!(a_entry.source, "both");
        assert_eq!(a_entry.post_count, 1);
        let spam_entry = suggestions
            .iter()
            .find(|s| s.name == "Spam Page")
            .expect("Spam Page phải có trong gợi ý");
        assert_eq!(spam_entry.source, "saved");
        assert_eq!(spam_entry.post_count, 0);

        db.delete_saved_author("Spam Page").unwrap();
        let suggestions_after = db.list_author_suggestions().unwrap();
        assert!(!suggestions_after.iter().any(|s| s.name == "Spam Page"));
        assert!(db.post_already_seen(accounts[0].id, &hash).unwrap());
        // Trùng theo ID bài viết trong cùng nhiệm vụ (dù URL khác format)
        assert!(db
            .is_post_duplicate(
                task_id,
                accounts[0].id,
                "https://www.facebook.com/groups/abc/permalink/123/?ref=1",
                "Nội dung hơi khác"
            )
            .unwrap());
        // Khác ID bài viết dù trùng nội dung → không chặn
        assert!(!db
            .is_post_duplicate(
                task_id,
                accounts[0].id,
                "https://www.facebook.com/groups/abc/posts/456/",
                "Hỏi nơi ôn thi"
            )
            .unwrap());
        // Khác nhiệm vụ và khác tài khoản → không chặn
        assert!(!db
            .is_post_duplicate(
                task_id + 999,
                accounts[0].id + 999,
                "https://www.facebook.com/groups/xyz/posts/789/",
                "Hỏi nơi ôn thi"
            )
            .unwrap());
        assert_eq!(db.count_account_replies_today(accounts[0].id).unwrap(), 1);

        // Xóa theo danh sách ID: bài bị xóa khỏi scraped_posts nhưng seen_posts vẫn giữ chống trùng
        let deleted = db.delete_posts_by_ids(&[post_id]).unwrap();
        assert_eq!(deleted, 1);
        assert!(db.get_post(post_id).is_err());
        assert!(db
            .is_post_duplicate(
                task_id,
                accounts[0].id,
                "https://www.facebook.com/groups/abc/posts/123/",
                "Hỏi nơi ôn thi"
            )
            .unwrap());

        // clear_posts xóa sạch cả seen_posts
        db.clear_posts().unwrap();
        assert!(!db
            .is_post_duplicate(
                task_id,
                accounts[0].id,
                "https://www.facebook.com/groups/abc/posts/123/",
                "Hỏi nơi ôn thi"
            )
            .unwrap());
    }

    #[test]
    fn test_settings_round_trip() {
        let db = Database::open_in_memory().unwrap();
        let mut settings = db.get_settings("C:\\Profiles").unwrap();
        assert_eq!(settings.chrome_profile_dir, "C:\\Profiles");
        assert_eq!(settings.debug_port, 9225);
        assert!(settings.minimize_to_tray);
        assert!(!settings.telegram.enabled);
        assert!(settings.telegram.bot_token.is_empty());
        assert_eq!(
            settings.telegram.target_type,
            crate::constants::telegram_target_type::CHAT
        );
        assert!(settings.telegram.chat_id.is_empty());
        assert!(settings.telegram.topic_id.is_empty());
        assert!(settings.telegram.reply_to_message_id.is_empty());
        assert!(settings.telegram.notify_on_task_complete);
        assert!(settings.telegram.notify_on_task_error);

        settings.debug_port = 9333;
        settings.theme = "dark".to_string();
        settings.ai_fallback_enabled = false;
        settings.minimize_to_tray = false;
        let test_key = "AIzaTestSecretKeyForDb_999";
        settings.ai_profiles[0].api_key = test_key.to_string();
        let test_tg_token = "123456789:AAH_test_telegram_token_xyz";
        settings.telegram = TelegramConfig {
            enabled: true,
            bot_token: test_tg_token.to_string(),
            target_type: crate::constants::telegram_target_type::CHANNEL_COMMENT.to_string(),
            chat_id: "-100987654321".to_string(),
            topic_id: "42".to_string(),
            reply_to_message_id: "1337".to_string(),
            notify_on_task_complete: false,
            notify_on_task_error: true,
        };
        db.save_settings(&settings).unwrap();

        let reloaded = db.get_settings("C:\\Profiles").unwrap();
        assert_eq!(reloaded.debug_port, 9333);
        assert_eq!(reloaded.theme, "dark");
        assert!(!reloaded.ai_fallback_enabled);
        assert!(!reloaded.minimize_to_tray);
        assert_eq!(reloaded.ai_profiles[0].api_key, test_key);
        assert!(reloaded.telegram.enabled);
        assert_eq!(reloaded.telegram.bot_token, test_tg_token);
        assert_eq!(
            reloaded.telegram.target_type,
            crate::constants::telegram_target_type::CHANNEL_COMMENT
        );
        assert_eq!(reloaded.telegram.chat_id, "-100987654321");
        assert_eq!(reloaded.telegram.topic_id, "42");
        assert_eq!(reloaded.telegram.reply_to_message_id, "1337");
        assert!(!reloaded.telegram.notify_on_task_complete);
        assert!(reloaded.telegram.notify_on_task_error);

        #[cfg(target_os = "windows")]
        {
            let raw_val: String = db
                .lock_conn()
                .unwrap()
                .query_row(
                    "SELECT value FROM settings WHERE key = ?1",
                    [crate::constants::setting_keys::AI_API_KEY],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(raw_val.starts_with(crate::constants::security::SECRET_DPAPI_PREFIX));
            assert!(!raw_val.contains(test_key));

            let raw_tg_val: String = db
                .lock_conn()
                .unwrap()
                .query_row(
                    "SELECT value FROM settings WHERE key = ?1",
                    [crate::constants::setting_keys::TELEGRAM_BOT_TOKEN],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(raw_tg_val.starts_with(crate::constants::security::SECRET_DPAPI_PREFIX));
            assert!(!raw_tg_val.contains(test_tg_token));
        }
    }
}

use anyhow::{Context, Result};
use rusqlite::{params, OptionalExtension, Row};

use crate::constants::post_status;
use crate::profiles::CsvProfile;
use crate::utils::{now_timestamp, today_like_prefix};

use super::models::Account;
use super::Database;

const ACCOUNT_SELECT_SQL: &str =
    "SELECT a.id, a.shortcut_name, a.profile_dir, a.theme_color, a.avatar_index,
            a.fb_name, a.fb_uid, a.note, a.enabled, a.last_run_at,
            (SELECT COUNT(*) FROM scraped_posts sp
             WHERE sp.account_id = a.id AND sp.status = ?1
               AND sp.replied_at LIKE ?2) AS replies_today
     FROM accounts a";

fn map_account_row(r: &Row) -> rusqlite::Result<Account> {
    Ok(Account {
        id: r.get(0)?,
        shortcut_name: r.get(1)?,
        profile_dir: r.get(2)?,
        theme_color: r.get(3)?,
        avatar_index: r.get(4)?,
        fb_name: r.get(5)?,
        fb_uid: r.get(6)?,
        note: r.get(7)?,
        enabled: r.get::<_, i64>(8)? != 0,
        last_run_at: r.get(9)?,
        replies_today: r.get(10)?,
    })
}

impl Database {
    pub fn sync_profiles(&self, profiles: &[CsvProfile]) -> Result<usize> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let mut count = 0;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO accounts (shortcut_name, profile_dir, theme_color, avatar_index)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(profile_dir) DO UPDATE SET
                   shortcut_name = excluded.shortcut_name,
                   theme_color = excluded.theme_color,
                   avatar_index = excluded.avatar_index",
            )?;
            for p in profiles {
                stmt.execute(params![
                    p.shortcut_name,
                    p.profile_dir,
                    p.theme_color,
                    p.avatar_index
                ])?;
                count += 1;
            }
        }
        tx.commit()?;
        Ok(count)
    }

    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        let conn = self.lock_conn()?;
        let today_prefix = today_like_prefix();
        let sql = format!("{} ORDER BY a.shortcut_name ASC", ACCOUNT_SELECT_SQL);
        let mut stmt = conn.prepare(&sql)?;

        let rows = stmt
            .query_map(params![post_status::REPLIED, today_prefix], map_account_row)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn get_account(&self, id: i64) -> Result<Account> {
        let conn = self.lock_conn()?;
        let today_prefix = today_like_prefix();
        let sql = format!("{} WHERE a.id = ?3", ACCOUNT_SELECT_SQL);
        conn.query_row(
            &sql,
            params![post_status::REPLIED, today_prefix, id],
            map_account_row,
        )
        .optional()?
        .with_context(|| format!("Không tìm thấy tài khoản ID {}", id))
    }

    pub fn update_account_meta(
        &self,
        id: i64,
        fb_name: &str,
        note: &str,
        enabled: bool,
    ) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE accounts SET fb_name = ?1, note = ?2, enabled = ?3 WHERE id = ?4",
            params![fb_name, note, if enabled { 1 } else { 0 }, id],
        )?;
        Ok(())
    }

    pub fn update_account_fb_uid(&self, id: i64, fb_uid: &str) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE accounts SET fb_uid = ?1 WHERE id = ?2",
            params![fb_uid.trim(), id],
        )?;
        Ok(())
    }

    pub fn mark_account_run(&self, id: i64) -> Result<()> {
        let conn = self.lock_conn()?;
        let now = now_timestamp();
        conn.execute(
            "UPDATE accounts SET last_run_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    pub fn count_account_replies_today(&self, account_id: i64) -> Result<i64> {
        let conn = self.lock_conn()?;
        let today_prefix = today_like_prefix();
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM scraped_posts
             WHERE account_id = ?1 AND status = ?2
               AND replied_at LIKE ?3",
            params![account_id, post_status::REPLIED, today_prefix],
            |r| r.get(0),
        )?;
        Ok(count)
    }
}

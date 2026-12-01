use anyhow::Result;
use rusqlite::params;

use crate::constants::defaults;
use crate::utils::now_timestamp;

use super::models::ActivityLog;
use super::Database;

impl Database {
    pub fn insert_activity_log(
        &self,
        timestamp: &str,
        level: &str,
        task_id: Option<i64>,
        message: &str,
    ) -> Result<ActivityLog> {
        let conn = self.lock_conn()?;
        let created_at = now_timestamp();
        conn.execute(
            "INSERT INTO activity_logs (timestamp, level, task_id, message, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![timestamp, level, task_id, message, created_at],
        )?;
        let id = conn.last_insert_rowid();

        // Tự động cắt gọn nếu vượt ngưỡng lưu trữ để DB luôn nhẹ
        if id % 100 == 0 {
            let _ = conn.execute(
                "DELETE FROM activity_logs
                 WHERE id NOT IN (
                     SELECT id FROM activity_logs ORDER BY id DESC LIMIT ?1
                 )",
                [defaults::ACTIVITY_LOGS_MAX_RETENTION],
            );
        }

        Ok(ActivityLog {
            id,
            timestamp: timestamp.to_string(),
            level: level.to_string(),
            task_id,
            message: message.to_string(),
            created_at,
        })
    }

    pub fn list_activity_logs(&self, limit: i64) -> Result<Vec<ActivityLog>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, level, task_id, message, created_at
             FROM activity_logs
             ORDER BY id DESC
             LIMIT ?1",
        )?;
        let mut rows = stmt
            .query_map([limit.max(1)], |r| {
                Ok(ActivityLog {
                    id: r.get(0)?,
                    timestamp: r.get(1)?,
                    level: r.get(2)?,
                    task_id: r.get(3)?,
                    message: r.get(4)?,
                    created_at: r.get(5)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        // Đảo lại theo thứ tự cũ -> mới để hiển thị nối tiếp xuống cuối như terminal
        rows.reverse();
        Ok(rows)
    }

    pub fn clear_activity_logs(&self) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM activity_logs", [])?;
        Ok(())
    }
}

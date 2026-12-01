use anyhow::Result;
use chrono::{Duration as ChronoDuration, Local};
use rusqlite::params;
use std::collections::HashMap;

use crate::constants::{date_range, defaults, post_status};
use crate::utils::today_like_prefix;

use super::models::{AccountStat, DailyStat, DashboardSummary, GroupStat};
use super::Database;

fn resolve_date_bounds(date_range: &str) -> (Option<String>, Option<String>) {
    let now = Local::now();
    let today_str = now.format("%Y-%m-%d").to_string();
    match date_range {
        date_range::TODAY => (Some(format!("{} 00:00:00", today_str)), None),
        date_range::YESTERDAY => {
            let yest = (now - ChronoDuration::days(1)).format("%Y-%m-%d").to_string();
            (
                Some(format!("{} 00:00:00", yest)),
                Some(format!("{} 00:00:00", today_str)),
            )
        }
        date_range::LAST_7D => {
            let start = (now - ChronoDuration::days(6)).format("%Y-%m-%d").to_string();
            (Some(format!("{} 00:00:00", start)), None)
        }
        date_range::LAST_30D => {
            let start = (now - ChronoDuration::days(29)).format("%Y-%m-%d").to_string();
            (Some(format!("{} 00:00:00", start)), None)
        }
        _ => (None, None),
    }
}

fn date_filter_clause(alias: &str) -> String {
    format!(
        "(?1 IS NULL OR {alias}.created_at >= ?1) AND (?2 IS NULL OR {alias}.created_at < ?2)"
    )
}

impl Database {
    pub fn get_dashboard_stats(&self, date_range: &str) -> Result<DashboardSummary> {
        let conn = self.lock_conn()?;
        let (start_bound, end_bound) = resolve_date_bounds(date_range);
        let today_prefix = today_like_prefix();
        let sp_filter = date_filter_clause("sp");

        // 1. KPI tổng hợp theo khoảng thời gian đang chọn
        let kpi_sql = format!(
            "SELECT
                COUNT(*) AS total_scanned,
                COALESCE(SUM(CASE WHEN sp.status != ?3 THEN 1 ELSE 0 END), 0) AS evaluated,
                COALESCE(SUM(CASE WHEN sp.status IN (?4, ?5, ?6) THEN 1 ELSE 0 END), 0) AS matched,
                COALESCE(SUM(CASE WHEN sp.status = ?5 THEN 1 ELSE 0 END), 0) AS replied,
                COALESCE(SUM(CASE WHEN sp.status = ?4 THEN 1 ELSE 0 END), 0) AS pending,
                COALESCE(SUM(CASE WHEN sp.status = ?6 THEN 1 ELSE 0 END), 0) AS failed,
                COALESCE(SUM(CASE WHEN sp.status = ?3 THEN 1 ELSE 0 END), 0) AS new_posts
             FROM scraped_posts sp
             WHERE {}",
            sp_filter
        );
        let (total_scanned, evaluated, matched, replied, pending, failed, new_posts) = conn
            .query_row(
                &kpi_sql,
                params![
                    start_bound,
                    end_bound,
                    post_status::NEW,
                    post_status::PENDING_APPROVAL,
                    post_status::REPLIED,
                    post_status::FAILED,
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, i64>(5)?,
                        r.get::<_, i64>(6)?,
                    ))
                },
            )?;

        // 2. Chỉ số hôm nay & tổng bài chờ duyệt toàn hệ thống (cho badge Sidebar)
        let (scanned_today, replied_today, total_pending_all) = conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN created_at LIKE ?1 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = ?2 AND replied_at LIKE ?1 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = ?3 THEN 1 ELSE 0 END), 0)
             FROM scraped_posts",
            params![today_prefix, post_status::REPLIED, post_status::PENDING_APPROVAL],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)),
        )?;

        // 3. Biểu đồ xu hướng 7 ngày gần nhất (luôn tính trên toàn bộ dữ liệu)
        let now = Local::now();
        let chart_days = defaults::DASHBOARD_DAILY_CHART_DAYS;
        let trend_start = format!(
            "{} 00:00:00",
            (now - ChronoDuration::days(chart_days - 1)).format("%Y-%m-%d")
        );

        let mut daily_map: HashMap<String, (i64, i64, i64)> = HashMap::new();
        {
            let mut stmt = conn.prepare(
                "SELECT substr(created_at, 1, 10) AS d,
                        COUNT(*) AS scanned,
                        COALESCE(SUM(CASE WHEN status IN (?2, ?3, ?4) THEN 1 ELSE 0 END), 0) AS matched
                 FROM scraped_posts
                 WHERE created_at >= ?1
                 GROUP BY d",
            )?;
            let rows = stmt.query_map(
                params![
                    trend_start,
                    post_status::PENDING_APPROVAL,
                    post_status::REPLIED,
                    post_status::FAILED,
                ],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)),
            )?;
            for row in rows {
                let (d, sc, mt) = row?;
                let entry = daily_map.entry(d).or_insert((0, 0, 0));
                entry.0 += sc;
                entry.1 += mt;
            }
        }
        {
            let mut stmt = conn.prepare(
                "SELECT substr(replied_at, 1, 10) AS d, COUNT(*) AS replied
                 FROM scraped_posts
                 WHERE status = ?1 AND replied_at IS NOT NULL AND replied_at >= ?2
                 GROUP BY d",
            )?;
            let rows = stmt.query_map(params![post_status::REPLIED, trend_start], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (d, rep) = row?;
                let entry = daily_map.entry(d).or_insert((0, 0, 0));
                entry.2 += rep;
            }
        }

        let mut daily = Vec::with_capacity(chart_days as usize);
        for offset in (0..chart_days).rev() {
            let d = now - ChronoDuration::days(offset);
            let date_key = d.format("%Y-%m-%d").to_string();
            let label = if offset == 0 {
                "Hôm nay".to_string()
            } else {
                d.format("%d/%m").to_string()
            };
            let (sc, mt, rep) = daily_map.get(&date_key).copied().unwrap_or((0, 0, 0));
            daily.push(DailyStat {
                date_key,
                label,
                scanned: sc,
                matched: mt,
                replied: rep,
            });
        }

        // 4. Thống kê theo Tài khoản
        let acc_sql = format!(
            "SELECT
                a.id, a.shortcut_name, a.theme_color, a.enabled,
                (SELECT COUNT(*) FROM scraped_posts sp2
                 WHERE sp2.account_id = a.id AND sp2.status = ?4 AND sp2.replied_at LIKE ?3) AS replies_today,
                COUNT(sp.id) AS scanned,
                COALESCE(SUM(CASE WHEN sp.status IN (?5, ?4, ?6) THEN 1 ELSE 0 END), 0) AS matched,
                COALESCE(SUM(CASE WHEN sp.status = ?4 THEN 1 ELSE 0 END), 0) AS replied,
                COALESCE(SUM(CASE WHEN sp.status = ?5 THEN 1 ELSE 0 END), 0) AS pending,
                COALESCE(SUM(CASE WHEN sp.status = ?6 THEN 1 ELSE 0 END), 0) AS failed
             FROM accounts a
             LEFT JOIN scraped_posts sp ON sp.account_id = a.id AND ({})
             GROUP BY a.id
             ORDER BY replied DESC, scanned DESC, a.shortcut_name ASC",
            sp_filter
        );
        let by_account = {
            let mut stmt = conn.prepare(&acc_sql)?;
            let rows = stmt
                .query_map(
                    params![
                        start_bound,
                        end_bound,
                        today_prefix,
                        post_status::REPLIED,
                        post_status::PENDING_APPROVAL,
                        post_status::FAILED,
                    ],
                    |r| {
                        Ok(AccountStat {
                            account_id: r.get(0)?,
                            name: r.get(1)?,
                            color: r.get(2)?,
                            enabled: r.get::<_, i64>(3)? != 0,
                            replies_today: r.get(4)?,
                            scanned: r.get(5)?,
                            matched: r.get(6)?,
                            replied: r.get(7)?,
                            pending: r.get(8)?,
                            failed: r.get(9)?,
                        })
                    },
                )?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };

        // 5. Thống kê theo Nhóm Facebook / Nhiệm vụ
        let group_sql = format!(
            "SELECT
                sp.task_id,
                COALESCE(NULLIF(TRIM(sp.source_title), ''), NULLIF(TRIM(t.name), ''), t.target_url) AS group_label,
                COALESCE(NULLIF(TRIM(t.name), ''), 'Nhiệm vụ #' || sp.task_id) AS task_name,
                COUNT(*) AS scanned,
                COALESCE(SUM(CASE WHEN sp.status != ?3 THEN 1 ELSE 0 END), 0) AS evaluated,
                COALESCE(SUM(CASE WHEN sp.status IN (?4, ?5, ?6) THEN 1 ELSE 0 END), 0) AS matched,
                COALESCE(SUM(CASE WHEN sp.status = ?5 THEN 1 ELSE 0 END), 0) AS replied,
                COALESCE(SUM(CASE WHEN sp.status = ?4 THEN 1 ELSE 0 END), 0) AS pending,
                COALESCE(SUM(CASE WHEN sp.status = ?6 THEN 1 ELSE 0 END), 0) AS failed
             FROM scraped_posts sp
             JOIN tasks t ON t.id = sp.task_id
             WHERE {}
             GROUP BY sp.task_id, group_label
             ORDER BY matched DESC, scanned DESC",
            sp_filter
        );
        let by_group = {
            let mut stmt = conn.prepare(&group_sql)?;
            let rows = stmt
                .query_map(
                    params![
                        start_bound,
                        end_bound,
                        post_status::NEW,
                        post_status::PENDING_APPROVAL,
                        post_status::REPLIED,
                        post_status::FAILED,
                    ],
                    |r| {
                        let task_id: i64 = r.get(0)?;
                        let label: String = r.get(1)?;
                        let task_name: String = r.get(2)?;
                        let scanned: i64 = r.get(3)?;
                        let evaluated_cnt: i64 = r.get(4)?;
                        let matched_cnt: i64 = r.get(5)?;
                        let match_rate = if evaluated_cnt > 0 {
                            (matched_cnt * 100 + evaluated_cnt / 2) / evaluated_cnt
                        } else {
                            0
                        };
                        Ok(GroupStat {
                            key: format!("{}::{}", task_id, label),
                            label,
                            task_name,
                            scanned,
                            evaluated: evaluated_cnt,
                            matched: matched_cnt,
                            match_rate,
                            replied: r.get(6)?,
                            pending: r.get(7)?,
                            failed: r.get(8)?,
                        })
                    },
                )?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            rows
        };

        let match_rate = if evaluated > 0 {
            (matched * 100 + evaluated / 2) / evaluated
        } else {
            0
        };

        Ok(DashboardSummary {
            total_scanned,
            scanned_today,
            evaluated,
            matched,
            match_rate,
            replied,
            replied_today,
            pending,
            failed,
            new_posts,
            total_pending_all,
            daily,
            by_account,
            by_group,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::TaskUpsert;
    use crate::profiles::CsvProfile;

    #[test]
    fn test_dashboard_stats_queries() {
        let db = Database::open_in_memory().unwrap();
        let rules = db.list_rules().unwrap();
        db.sync_profiles(&[CsvProfile {
            shortcut_name: "01-acc".into(),
            profile_dir: "Default".into(),
            theme_color: "#1E88E5".into(),
            avatar_index: 27,
        }])
        .unwrap();
        let accounts = db.list_accounts().unwrap();

        let task_id = db
            .upsert_task(&TaskUpsert {
                id: None,
                name: "Nhiệm vụ test".into(),
                account_id: accounts[0].id,
                target_url: "https://www.facebook.com/groups/test".into(),
                rule_id: rules[0].id,
                schedule_time: "08:30".into(),
                schedule_enabled: false,
                mode: "manual_approve".into(),
                max_posts: 15,
                time_window_minutes: 0,
                max_replies_per_day: 5,
                delay_min_sec: 2,
                delay_max_sec: 5,
                reply_delay_min_sec: 25,
                reply_delay_max_sec: 60,
                close_tab_after_run: true,
                like_before_comment: true,
                author_filter_mode: "all".into(),
                author_filter_names: vec![],
            })
            .unwrap();

        // Bài 1: hôm nay, pending_approval
        let p1 = db
            .insert_scraped_post(
                task_id,
                accounts[0].id,
                "h1",
                "https://www.facebook.com/groups/test/posts/1/",
                "1 giờ",
                "Nhóm Test",
                "2026-12-01 08:00",
                "Tác giả 1",
                "Nội dung bài 1",
                Some(rules[0].id),
                "Khớp",
                post_status::PENDING_APPROVAL,
                "Chào bạn 1",
                "",
            )
            .unwrap();
        assert!(p1 > 0);

        // Bài 2: 10 ngày trước, replied
        let p2 = db
            .insert_scraped_post(
                task_id,
                accounts[0].id,
                "h2",
                "https://www.facebook.com/groups/test/posts/2/",
                "10 ngày",
                "Nhóm Test",
                "2026-11-20 08:00",
                "Tác giả 2",
                "Nội dung bài 2",
                Some(rules[0].id),
                "Khớp",
                post_status::REPLIED,
                "Chào bạn 2",
                "",
            )
            .unwrap();
        let old_ts = format!(
            "{} 10:00:00",
            (Local::now() - ChronoDuration::days(10)).format("%Y-%m-%d")
        );
        {
            let conn = db.lock_conn().unwrap();
            conn.execute(
                "UPDATE scraped_posts SET created_at = ?1, replied_at = ?1 WHERE id = ?2",
                params![old_ts, p2],
            )
            .unwrap();
        }

        let today = db.get_dashboard_stats(date_range::TODAY).unwrap();
        assert_eq!(today.total_scanned, 1);
        assert_eq!(today.pending, 1);
        assert_eq!(today.replied, 0);
        assert_eq!(today.total_pending_all, 1);
        assert_eq!(today.daily.len(), 7);

        let all = db.get_dashboard_stats(date_range::ALL).unwrap();
        assert_eq!(all.total_scanned, 2);
        assert_eq!(all.matched, 2);
        assert_eq!(all.replied, 1);
        assert_eq!(all.pending, 1);
        assert_eq!(all.scanned_today, 1);
        assert_eq!(all.total_pending_all, 1);
        assert_eq!(all.by_account.len(), 1);
        assert_eq!(all.by_account[0].scanned, 2);
        assert_eq!(all.by_group.len(), 1);
        assert_eq!(all.by_group[0].label, "Nhóm Test");
        assert_eq!(all.by_group[0].match_rate, 100);
    }
}

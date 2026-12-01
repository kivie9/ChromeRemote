use chrono::{DateTime, Datelike, Local, Timelike};
use std::collections::HashSet;

use crate::constants::schedule;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronField {
    pub wildcard: bool,
    pub values: HashSet<u32>,
}

impl CronField {
    pub fn matches(&self, val: u32) -> bool {
        self.values.contains(&val)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpr {
    pub minute: CronField,
    pub hour: CronField,
    pub dom: CronField,
    pub month: CronField,
    pub dow: CronField,
}

impl CronExpr {
    pub fn matches_datetime(&self, dt: &DateTime<Local>) -> bool {
        let m = dt.minute();
        let h = dt.hour();
        let dom = dt.day();
        let month = dt.month();
        let dow = dt.weekday().num_days_from_sunday(); // 0 = Sunday .. 6 = Saturday

        if !self.minute.matches(m) || !self.hour.matches(h) || !self.month.matches(month) {
            return false;
        }

        let dom_match = self.dom.matches(dom);
        let dow_match = self.dow.matches(dow);
        if !self.dom.wildcard && !self.dow.wildcard {
            dom_match || dow_match
        } else {
            dom_match && dow_match
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedSchedule {
    Fixed {
        times: Vec<String>,
        days: HashSet<u32>,
    },
    Interval {
        every_minutes: u32,
        start_min: u32,
        end_min: u32,
        days: HashSet<u32>,
    },
    Cron(Box<CronExpr>),
}

impl ParsedSchedule {
    pub fn matches_datetime(&self, dt: &DateTime<Local>) -> bool {
        let dow = dt.weekday().num_days_from_sunday();
        match self {
            ParsedSchedule::Fixed { times, days } => {
                if !days.contains(&dow) {
                    return false;
                }
                let hm = format!("{:02}:{:02}", dt.hour(), dt.minute());
                times.iter().any(|t| t == &hm)
            }
            ParsedSchedule::Interval {
                every_minutes,
                start_min,
                end_min,
                days,
            } => {
                if !days.contains(&dow) {
                    return false;
                }
                let now_min = dt.hour() * 60 + dt.minute();
                if start_min <= end_min {
                    now_min >= *start_min
                        && now_min <= *end_min
                        && (now_min - *start_min).is_multiple_of(*every_minutes)
                } else {
                    let span = *end_min + schedule::MINUTES_PER_DAY - *start_min;
                    let dist = if now_min >= *start_min {
                        now_min - *start_min
                    } else {
                        now_min + schedule::MINUTES_PER_DAY - *start_min
                    };
                    dist <= span && dist.is_multiple_of(*every_minutes)
                }
            }
            ParsedSchedule::Cron(cron) => cron.matches_datetime(dt),
        }
    }
}

fn all_weekdays() -> HashSet<u32> {
    (0..=6).collect()
}

fn split_days_suffix(raw: &str) -> Result<(&str, HashSet<u32>), String> {
    let Some((head, days_raw)) = raw.split_once(schedule::DAYS_SEPARATOR) else {
        return Ok((raw, all_weekdays()));
    };
    let trimmed_days = days_raw.trim();
    if trimmed_days.is_empty() {
        return Err("Danh sách ngày chạy trong tuần không được để trống sau dấu '#'.".to_string());
    }
    let mut days = HashSet::new();
    for part in trimmed_days.split(',') {
        let seg = part.trim();
        if seg.is_empty() {
            return Err("Danh sách ngày chạy trong tuần có dấu phẩy thừa.".to_string());
        }
        let d = seg
            .parse::<u32>()
            .map_err(|_| format!("Giá trị thứ '{}' không hợp lệ (dùng 0..6 hoặc 7 cho CN).", seg))?;
        if d > 7 {
            return Err(format!("Giá trị thứ '{}' phải nằm trong 0..7.", seg));
        }
        days.insert(if d == 7 { 0 } else { d });
    }
    Ok((head.trim(), days))
}

fn parse_hhmm_minutes(raw: &str) -> Option<(u32, String)> {
    let trimmed = raw.trim();
    let mut pieces = trimmed.split(':');
    let (Some(h_str), Some(m_str), None) = (pieces.next(), pieces.next(), pieces.next()) else {
        return None;
    };
    if h_str.is_empty() || h_str.len() > 2 || m_str.len() != 2 {
        return None;
    }
    let (Ok(h), Ok(m)) = (h_str.parse::<u32>(), m_str.parse::<u32>()) else {
        return None;
    };
    if h <= 23 && m <= 59 {
        Some((h * 60 + m, format!("{:02}:{:02}", h, m)))
    } else {
        None
    }
}

/// Phân tách chuỗi mốc giờ cố định `HH:MM` (cách nhau bởi dấu phẩy, chấm phẩy, khoảng trắng hoặc xuống dòng).
pub fn parse_fixed_schedule_times(raw: &str) -> Vec<String> {
    let head = raw
        .split_once(schedule::DAYS_SEPARATOR)
        .map(|(h, _)| h)
        .unwrap_or(raw);
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for part in head.split([',', ';', '\n', ' ']) {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((_, formatted)) = parse_hhmm_minutes(trimmed) {
            if seen.insert(formatted.clone()) {
                out.push(formatted);
            }
        }
    }
    out.sort();
    out
}

fn parse_interval_schedule(body: &str) -> Result<ParsedSchedule, String> {
    let (core, days) = split_days_suffix(body.trim())?;
    let trimmed = core.trim();
    if trimmed.is_empty() {
        return Err("Thiếu chu kỳ phút sau 'every:' (ví dụ every:30@08:00-22:00).".to_string());
    }

    let (minutes_str, start_min, end_min) = if let Some((mins, window)) = trimmed.split_once('@') {
        let (start_s, end_s) = window.split_once('-').ok_or_else(|| {
            "Khung giờ hoạt động phải có dạng HH:MM-HH:MM (ví dụ 08:00-22:00).".to_string()
        })?;
        let (start_m, _) = parse_hhmm_minutes(start_s).ok_or_else(|| {
            format!(
                "Giờ bắt đầu '{}' không hợp lệ (cần định dạng HH:MM).",
                start_s.trim()
            )
        })?;
        let (end_m, _) = parse_hhmm_minutes(end_s).ok_or_else(|| {
            format!(
                "Giờ kết thúc '{}' không hợp lệ (cần định dạng HH:MM).",
                end_s.trim()
            )
        })?;
        (mins.trim(), start_m, end_m)
    } else {
        (trimmed, 0, schedule::MINUTES_PER_DAY - 1)
    };

    let every_minutes = minutes_str.parse::<u32>().map_err(|_| {
        format!(
            "Chu kỳ phút '{}' không hợp lệ (cần số nguyên từ {} đến {}).",
            minutes_str,
            schedule::INTERVAL_MIN_MINUTES,
            schedule::INTERVAL_MAX_MINUTES
        )
    })?;

    if !(schedule::INTERVAL_MIN_MINUTES..=schedule::INTERVAL_MAX_MINUTES).contains(&every_minutes) {
        return Err(format!(
            "Chu kỳ chạy định kỳ phải từ {} đến {} phút.",
            schedule::INTERVAL_MIN_MINUTES,
            schedule::INTERVAL_MAX_MINUTES
        ));
    }

    Ok(ParsedSchedule::Interval {
        every_minutes,
        start_min,
        end_min,
        days,
    })
}

fn parse_cron_field(
    token: &str,
    min: u32,
    max: u32,
    field_name: &str,
    normalize_sunday: bool,
) -> Result<CronField, String> {
    let raw = token.trim();
    if raw.is_empty() {
        return Err(format!("Trường cron '{}' không được để trống.", field_name));
    }
    let wildcard = raw == "*";
    let mut values = HashSet::new();

    for part in raw.split(',') {
        let seg = part.trim();
        if seg.is_empty() {
            return Err(format!(
                "Trường cron '{}' có dấu phẩy thừa hoặc phần rỗng ('{}').",
                field_name, raw
            ));
        }

        let (range_part, step) = if let Some((left, step_str)) = seg.split_once('/') {
            let step_val = step_str.trim().parse::<u32>().map_err(|_| {
                format!(
                    "Bước nhảy '{}' trong trường '{}' không hợp lệ.",
                    step_str.trim(),
                    field_name
                )
            })?;
            if step_val == 0 {
                return Err(format!(
                    "Bước nhảy trong trường '{}' phải lớn hơn 0.",
                    field_name
                ));
            }
            (left.trim(), step_val)
        } else {
            (seg, 1)
        };

        let (start, end) = if range_part == "*" {
            (min, max)
        } else if let Some((a_str, b_str)) = range_part.split_once('-') {
            let a = a_str.trim().parse::<u32>().map_err(|_| {
                format!(
                    "Giá trị '{}' trong trường '{}' không hợp lệ.",
                    a_str.trim(),
                    field_name
                )
            })?;
            let b = b_str.trim().parse::<u32>().map_err(|_| {
                format!(
                    "Giá trị '{}' trong trường '{}' không hợp lệ.",
                    b_str.trim(),
                    field_name
                )
            })?;
            if a < min || a > max || b < min || b > max {
                return Err(format!(
                    "Khoảng {}-{} trong trường '{}' phải nằm trong {}..{}.",
                    a, b, field_name, min, max
                ));
            }
            if a > b {
                return Err(format!(
                    "Khoảng {}-{} trong trường '{}' không hợp lệ (số đầu lớn hơn số cuối).",
                    a, b, field_name
                ));
            }
            (a, b)
        } else {
            let single = range_part.parse::<u32>().map_err(|_| {
                format!(
                    "Giá trị '{}' trong trường '{}' không hợp lệ.",
                    range_part, field_name
                )
            })?;
            if single < min || single > max {
                return Err(format!(
                    "Giá trị {} trong trường '{}' phải nằm trong {}..{}.",
                    single, field_name, min, max
                ));
            }
            if seg.contains('/') {
                (single, max)
            } else {
                (single, single)
            }
        };

        let mut cur = start;
        while cur <= end {
            let normalized = if normalize_sunday && cur == 7 { 0 } else { cur };
            values.insert(normalized);
            cur = match cur.checked_add(step) {
                Some(next) => next,
                None => break,
            };
        }
    }

    Ok(CronField { wildcard, values })
}

fn parse_cron_schedule(body: &str) -> Result<ParsedSchedule, String> {
    let parts: Vec<&str> = body.split_whitespace().collect();
    if parts.len() != schedule::CRON_FIELD_COUNT {
        return Err(format!(
            "Biểu thức cron phải có đúng {} trường: phút giờ ngày tháng thứ (ví dụ: */15 8-22 * * *).",
            schedule::CRON_FIELD_COUNT
        ));
    }

    let minute = parse_cron_field(parts[0], 0, 59, "phút", false)?;
    let hour = parse_cron_field(parts[1], 0, 23, "giờ", false)?;
    let dom = parse_cron_field(parts[2], 1, 31, "ngày", false)?;
    let month = parse_cron_field(parts[3], 1, 12, "tháng", false)?;
    let dow = parse_cron_field(parts[4], 0, 7, "thứ", true)?;

    Ok(ParsedSchedule::Cron(Box::new(CronExpr {
        minute,
        hour,
        dom,
        month,
        dow,
    })))
}

pub fn parse_schedule(raw: &str) -> Result<ParsedSchedule, String> {
    let trimmed = raw.trim();
    if let Some(body) = trimmed.strip_prefix(schedule::PREFIX_EVERY) {
        return parse_interval_schedule(body);
    }
    if let Some(body) = trimmed.strip_prefix(schedule::PREFIX_CRON) {
        return parse_cron_schedule(body);
    }
    let (core, days) = split_days_suffix(trimmed)?;
    let times = parse_fixed_schedule_times(core);
    if times.is_empty() {
        return Err("Chưa có mốc giờ chạy hợp lệ (định dạng HH:MM).".to_string());
    }
    Ok(ParsedSchedule::Fixed { times, days })
}

pub fn schedule_matches_datetime(raw: &str, dt: &DateTime<Local>) -> bool {
    parse_schedule(raw).is_ok_and(|parsed| parsed.matches_datetime(dt))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn dt(year: i32, month: u32, day: u32, hour: u32, min: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(year, month, day, hour, min, 0)
            .unwrap()
    }

    #[test]
    fn test_fixed_schedule_times_compat() {
        assert_eq!(parse_fixed_schedule_times("08:30"), vec!["08:30"]);
        assert_eq!(
            parse_fixed_schedule_times("8:30, 12:30; 17:30, 08:30, 25:99, invalid"),
            vec!["08:30", "12:30", "17:30"]
        );
        assert!(parse_fixed_schedule_times("").is_empty());

        let parsed = parse_schedule("08:30, 20:00").unwrap();
        assert!(parsed.matches_datetime(&dt(2026, 12, 1, 8, 30)));
        assert!(parsed.matches_datetime(&dt(2026, 12, 1, 20, 0)));
        assert!(!parsed.matches_datetime(&dt(2026, 12, 1, 9, 30)));
        assert!(parse_schedule("").is_err());
    }

    #[test]
    fn test_interval_schedule_normal_and_staggered() {
        let sched = "every:30@08:10-22:10";
        assert!(schedule_matches_datetime(sched, &dt(2026, 12, 1, 8, 10)));
        assert!(schedule_matches_datetime(sched, &dt(2026, 12, 1, 8, 40)));
        assert!(schedule_matches_datetime(sched, &dt(2026, 12, 1, 22, 10)));
        assert!(!schedule_matches_datetime(sched, &dt(2026, 12, 1, 8, 0)));
        assert!(!schedule_matches_datetime(sched, &dt(2026, 12, 1, 8, 25)));
        assert!(!schedule_matches_datetime(sched, &dt(2026, 12, 1, 22, 40)));
    }

    #[test]
    fn test_interval_schedule_full_day_and_cross_midnight() {
        let full_day = "every:60";
        assert!(schedule_matches_datetime(full_day, &dt(2026, 12, 1, 0, 0)));
        assert!(schedule_matches_datetime(full_day, &dt(2026, 12, 1, 15, 0)));
        assert!(!schedule_matches_datetime(full_day, &dt(2026, 12, 1, 15, 30)));

        let night = "every:30@22:00-02:00";
        assert!(schedule_matches_datetime(night, &dt(2026, 12, 1, 22, 0)));
        assert!(schedule_matches_datetime(night, &dt(2026, 12, 1, 23, 30)));
        assert!(schedule_matches_datetime(night, &dt(2026, 12, 2, 0, 0)));
        assert!(schedule_matches_datetime(night, &dt(2026, 12, 2, 2, 0)));
        assert!(!schedule_matches_datetime(night, &dt(2026, 12, 2, 2, 30)));
        assert!(!schedule_matches_datetime(night, &dt(2026, 12, 2, 12, 0)));
    }

    #[test]
    fn test_interval_validation_errors() {
        assert!(parse_schedule("every:4@08:00-22:00").is_err());
        assert!(parse_schedule("every:721@08:00-22:00").is_err());
        assert!(parse_schedule("every:abc").is_err());
        assert!(parse_schedule("every:30@25:00-22:00").is_err());
        assert!(parse_schedule("every:30@08:00").is_err());
    }

    #[test]
    fn test_cron_schedule_matching() {
        // 2026-12-01 is Tuesday (dow = 2); 2026-12-06 is Sunday (dow = 0)
        let weekday_step = "cron:*/15 8-22 * * 1-5";
        assert!(schedule_matches_datetime(weekday_step, &dt(2026, 12, 1, 8, 0)));
        assert!(schedule_matches_datetime(weekday_step, &dt(2026, 12, 1, 22, 45)));
        assert!(!schedule_matches_datetime(weekday_step, &dt(2026, 12, 1, 7, 45)));
        assert!(!schedule_matches_datetime(weekday_step, &dt(2026, 12, 6, 10, 0)));

        // Sunday as 7 and 0
        assert!(schedule_matches_datetime("cron:0 10 * * 7", &dt(2026, 12, 6, 10, 0)));
        assert!(schedule_matches_datetime("cron:0 10 * * 0", &dt(2026, 12, 6, 10, 0)));

        // Lists and a/step and ranges with step
        assert!(schedule_matches_datetime("cron:5,20,35 8-12/2 * * *", &dt(2026, 12, 1, 10, 20)));
        assert!(!schedule_matches_datetime("cron:5,20,35 8-12/2 * * *", &dt(2026, 12, 1, 11, 20)));
        assert!(schedule_matches_datetime("cron:5/15 * * * *", &dt(2026, 12, 1, 11, 50)));
        assert!(!schedule_matches_datetime("cron:5/15 * * * *", &dt(2026, 12, 1, 11, 0)));

        // Vixie DOM + DOW OR semantics when both are non-wildcard:
        // 2026-12-01 is Tuesday (dow=2, dom=1). Match dom=15 OR dow=2 -> true!
        assert!(schedule_matches_datetime("cron:0 9 15 * 2", &dt(2026, 12, 1, 9, 0)));
        // 2026-12-01 with dom=15 OR dow=3 -> false!
        assert!(!schedule_matches_datetime("cron:0 9 15 * 3", &dt(2026, 12, 1, 9, 0)));
    }

    #[test]
    fn test_cron_validation_errors() {
        assert!(parse_schedule("cron:* * * *").is_err());
        assert!(parse_schedule("cron:*/0 * * * *").is_err());
        assert!(parse_schedule("cron:60 * * * *").is_err());
        assert!(parse_schedule("cron:0 24 * * *").is_err());
        assert!(parse_schedule("cron:0 10 0 * *").is_err());
        assert!(parse_schedule("cron:0 10 20-10 * *").is_err());
        assert!(parse_schedule("cron:0 10 * * 8").is_err());
        assert!(parse_schedule("cron:1,,2 * * * *").is_err());
    }

    #[test]
    fn test_day_of_week_suffix_for_interval_and_fixed() {
        // 2026-12-01 is Tuesday (dow = 2); 2026-12-06 is Sunday (dow = 0)
        let weekday_interval = "every:60@08:00-22:00#1,2,3,4,5";
        assert!(schedule_matches_datetime(weekday_interval, &dt(2026, 12, 1, 9, 0)));
        assert!(!schedule_matches_datetime(weekday_interval, &dt(2026, 12, 6, 9, 0)));

        let weekend_fixed = "08:30, 17:30#0,6";
        assert!(schedule_matches_datetime(weekend_fixed, &dt(2026, 12, 6, 8, 30)));
        assert!(!schedule_matches_datetime(weekend_fixed, &dt(2026, 12, 1, 8, 30)));
        assert_eq!(
            parse_fixed_schedule_times(weekend_fixed),
            vec!["08:30", "17:30"]
        );

        assert!(parse_schedule("every:30@08:00-22:00#8").is_err());
        assert!(parse_schedule("08:30#").is_err());
        assert!(parse_schedule("08:30#1,,2").is_err());
    }
}

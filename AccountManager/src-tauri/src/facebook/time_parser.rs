use chrono::{Datelike, Duration as ChronoDuration, Local, NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;
use std::sync::OnceLock;

use crate::db::strip_zero_width;

pub fn format_time_window(minutes: i32) -> String {
    if minutes <= 0 {
        return "Không giới hạn".to_string();
    }
    if minutes % (24 * 60) == 0 {
        format!("{} ngày", minutes / (24 * 60))
    } else if minutes % 60 == 0 {
        format!("{} giờ", minutes / 60)
    } else {
        format!("{} phút", minutes)
    }
}

pub fn snippet(s: &str, max_chars: usize) -> String {
    let clean: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = clean.chars();
    let cut: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}...", cut)
    } else {
        cut
    }
}

fn parse_hm(text: &str) -> Option<NaiveTime> {
    static HM_RE: OnceLock<Regex> = OnceLock::new();
    let re = HM_RE
        .get_or_init(|| Regex::new(r"(?i)(\d{1,2})[:h](\d{2})(?:\s*(am|pm))?").unwrap());
    let caps = re.captures(text)?;
    let mut h: u32 = caps.get(1)?.as_str().parse().ok()?;
    let m: u32 = caps.get(2)?.as_str().parse().ok()?;
    if let Some(ampm) = caps.get(3) {
        let ap = ampm.as_str().to_lowercase();
        if ap == "pm" && h < 12 {
            h += 12;
        } else if ap == "am" && h == 12 {
            h = 0;
        }
    }
    NaiveTime::from_hms_opt(h, m, 0)
}

fn parse_en_month(name: &str) -> Option<u32> {
    match name.to_lowercase().as_str() {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "sept" | "september" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => None,
    }
}

fn age_from_date(
    day: u32,
    month: u32,
    explicit_year: Option<i32>,
    time_hint: &str,
    now: chrono::DateTime<Local>,
) -> Option<i64> {
    let mut year = explicit_year.unwrap_or_else(|| now.year());
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    let t = parse_hm(time_hint).unwrap_or_else(|| now.time());
    let mut dt = NaiveDateTime::new(date, t);
    if explicit_year.is_none() && dt > now.naive_local() + ChronoDuration::days(1) {
        year -= 1;
        if let Some(prev_d) = NaiveDate::from_ymd_opt(year, month, day) {
            dt = NaiveDateTime::new(prev_d, t);
        }
    }
    Some((now.naive_local() - dt).num_minutes().max(0))
}

/// Phân tích chuỗi thời gian đăng bài của Facebook (tiếng Việt & tiếng Anh) ra số phút đã trôi qua so với `now`.
pub fn parse_post_age_minutes(raw: &str, now: chrono::DateTime<Local>) -> Option<i64> {
    let cleaned = strip_zero_width(raw).to_lowercase();
    let s = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() {
        return None;
    }

    // 1. Vừa xong / Just now
    if s.contains("vừa xong") || s.contains("just now") || s.contains("mới đây") {
        return Some(0);
    }

    // 2. Hôm qua / Yesterday
    if s.contains("hôm qua") || s.contains("yesterday") {
        let yesterday_date = now.date_naive() - ChronoDuration::days(1);
        let t = parse_hm(&s).unwrap_or_else(|| now.time());
        let dt = NaiveDateTime::new(yesterday_date, t);
        return Some((now.naive_local() - dt).num_minutes().max(0));
    }

    // 3. Ngày tháng cụ thể kiểu tiếng Việt: "25 tháng 11 lúc 10:20", "25 thg 11, 2025", "25/11 lúc 10:20"
    static VN_DATE_RE: OnceLock<Regex> = OnceLock::new();
    let vn_date_re = VN_DATE_RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(\d{1,2})\s*(?:tháng|thg|\/)\s*(\d{1,2})(?:(?:\s*,?\s*|\s+năm\s+|\/)(\d{4}))?",
        )
        .unwrap()
    });
    if let Some(caps) = vn_date_re.captures(&s) {
        let day: u32 = caps.get(1)?.as_str().parse().ok()?;
        let month: u32 = caps.get(2)?.as_str().parse().ok()?;
        let explicit_year: Option<i32> = caps.get(3).and_then(|m| m.as_str().parse().ok());
        return age_from_date(day, month, explicit_year, &s, now);
    }

    // 4a. Ngày tháng kiểu tiếng Anh: "November 25 at 10:20 AM", "Nov 25, 2025"
    static EN_DATE1_RE: OnceLock<Regex> = OnceLock::new();
    let en_date1_re = EN_DATE1_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\s+(\d{1,2})\b(?:\s*,?\s*(\d{4})\b)?").unwrap()
    });
    if let Some(caps) = en_date1_re.captures(&s) {
        let month = parse_en_month(caps.get(1)?.as_str())?;
        let day: u32 = caps.get(2)?.as_str().parse().ok()?;
        let explicit_year: Option<i32> = caps.get(3).and_then(|m| m.as_str().parse().ok());
        return age_from_date(day, month, explicit_year, &s, now);
    }

    // 4b. Ngày tháng kiểu tiếng Anh đảo: "25 Nov 2025", "25 November at 10:00"
    static EN_DATE2_RE: OnceLock<Regex> = OnceLock::new();
    let en_date2_re = EN_DATE2_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(\d{1,2})\s+(jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)(?:\s*,?\s*(\d{4}))?").unwrap()
    });
    if let Some(caps) = en_date2_re.captures(&s) {
        let day: u32 = caps.get(1)?.as_str().parse().ok()?;
        let month = parse_en_month(caps.get(2)?.as_str())?;
        let explicit_year: Option<i32> = caps.get(3).and_then(|m| m.as_str().parse().ok());
        return age_from_date(day, month, explicit_year, &s, now);
    }

    // 5. Thời gian tương đối: X giây / phút / giờ / tiếng / ngày / tuần / tháng / năm
    static REL_RE: OnceLock<Regex> = OnceLock::new();
    let rel_re = REL_RE.get_or_init(|| {
        Regex::new(r"(?i)\b(\d+)\s*(giây|secs?|seconds?|s|phút|mins?|minutes?|p|m|giờ|tiếng|hrs?|hours?|g|h|ngày|days?|d|tuần|weeks?|w|tháng|months?|năm|years?|y)\b").unwrap()
    });
    if let Some(caps) = rel_re.captures(&s) {
        let n: i64 = caps.get(1)?.as_str().parse().ok()?;
        let unit = caps.get(2)?.as_str().to_lowercase();
        let mins = match unit.as_str() {
            "giây" | "sec" | "secs" | "second" | "seconds" | "s" => n / 60,
            "phút" | "min" | "mins" | "minute" | "minutes" | "p" | "m" => n,
            "giờ" | "tiếng" | "hr" | "hrs" | "hour" | "hours" | "g" | "h" => n * 60,
            "ngày" | "day" | "days" | "d" => n * 24 * 60,
            "tuần" | "week" | "weeks" | "w" => n * 7 * 24 * 60,
            "tháng" | "month" | "months" => n * 30 * 24 * 60,
            "năm" | "year" | "years" | "y" => n * 365 * 24 * 60,
            _ => return None,
        };
        return Some(mins);
    }

    None
}

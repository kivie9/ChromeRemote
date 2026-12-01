use regex::Regex;
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

use crate::utils::normalize_whitespace_lower;

/// Loại bỏ các ký tự ẩn (zero-width / BOM) thường gặp trong DOM Facebook.
pub fn strip_zero_width(input: &str) -> String {
    input
        .chars()
        .filter(|&c| !matches!(c, '\u{034f}' | '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{feff}'))
        .collect()
}

/// Làm sạch nội dung bài viết: loại bỏ ký tự ẩn và các chữ nút bấm thừa ("Xem thêm", "Ẩn bớt", "See more", "See less") ở cuối bài.
pub fn clean_post_content(content: &str) -> String {
    static TRAILING_BTN_RE: OnceLock<Regex> = OnceLock::new();
    let re = TRAILING_BTN_RE.get_or_init(|| {
        Regex::new(r"(?i)(?:[\s\u{00A0}]*(?:…|\.{2,})?[\s\u{00A0}]*(?:xem\s+thêm|see\s+more|ẩn\s+bớt|see\s+less|xem\s+bản\s+dịch|see\s+translation|xem\s+bản\s+gốc|see\s+original)[\s\u{00A0}…]*)+$").unwrap()
    });
    let stripped_zw = strip_zero_width(content);
    let trimmed = stripped_zw.trim();
    let cleaned = re.replace(trimmed, "");
    cleaned.trim().to_string()
}

/// Rút trích khóa chuẩn hóa từ URL bài viết Facebook để nhận diện trùng dù khác tham số tracking / định dạng URL.
pub fn extract_canonical_post_key(post_url: &str) -> String {
    let raw = post_url.trim();
    if raw.is_empty() {
        return String::new();
    }

    static ID_RES: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    let patterns = ID_RES.get_or_init(|| {
        vec![
            ("fb_post", Regex::new(r"(?i)/posts/(\d+)").unwrap()),
            ("fb_post", Regex::new(r"(?i)/permalink/(\d+)").unwrap()),
            ("fb_post", Regex::new(r"(?i)[?&]story_fbid=(\d+)").unwrap()),
            ("fb_post", Regex::new(r"(?i)[?&]set=gm\.(\d+)").unwrap()),
            ("fb_post", Regex::new(r"(?i)[?&]set=pcb\.(\d+)").unwrap()),
            ("fb_post", Regex::new(r"(?i)[?&]multi_permalinks=(\d+)").unwrap()),
            ("fb_pfbid", Regex::new(r"(pfbid[A-Za-z0-9]+)").unwrap()),
            ("fb_listing", Regex::new(r"(?i)/commerce/listing/(\d+)").unwrap()),
            ("fb_item", Regex::new(r"(?i)/marketplace/item/(\d+)").unwrap()),
            ("fb_event", Regex::new(r"(?i)/events/(\d+)").unwrap()),
            ("fb_photo", Regex::new(r"(?i)[?&]fbid=(\d+)").unwrap()),
        ]
    });

    for (prefix, re) in patterns {
        if let Some(caps) = re.captures(raw) {
            if let Some(m) = caps.get(1) {
                return format!("{}:{}", prefix, m.as_str());
            }
        }
    }

    let no_query = raw
        .split('?')
        .next()
        .unwrap_or(raw)
        .split('#')
        .next()
        .unwrap_or(raw);
    no_query.trim_end_matches('/').to_lowercase()
}

/// Hash nội dung đã chuẩn hóa (bỏ chữ Xem thêm/Ẩn bớt, viết thường, gộp khoảng trắng) để check trùng kể cả khi thiếu link hoặc khác link.
pub fn compute_content_hash(content: &str) -> String {
    let cleaned = clean_post_content(content);
    let normalized = normalize_whitespace_lower(&cleaned);
    if normalized.is_empty() {
        return String::new();
    }
    let mut hasher = Sha256::new();
    hasher.update(normalized.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn compute_post_hash(post_url: &str, content: &str) -> String {
    let mut hasher = Sha256::new();
    let canonical = extract_canonical_post_key(post_url);
    if !canonical.is_empty() {
        hasher.update(canonical.as_bytes());
    } else {
        let cleaned = clean_post_content(content);
        let normalized = normalize_whitespace_lower(&cleaned);
        hasher.update(normalized.as_bytes());
    }
    hex::encode(hasher.finalize())
}

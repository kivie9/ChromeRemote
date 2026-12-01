use regex::Regex;
use std::sync::OnceLock;

/// Nếu URL là trang Facebook Groups (không phải link bài viết cụ thể / mục con),
/// tự động gắn `?sorting_setting=CHRONOLOGICAL` để Facebook luôn hiển thị bài viết mới nhất trước.
pub fn ensure_group_chronological_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    static GROUP_ROOT_RE: OnceLock<Regex> = OnceLock::new();
    let group_re = GROUP_ROOT_RE.get_or_init(|| {
        Regex::new(r"(?i)^https?://(?:www\.|m\.|mbasic\.)?facebook\.com/groups/[^/?#]+/?(?:[?#].*)?$")
            .unwrap()
    });
    if !group_re.is_match(trimmed) {
        return trimmed.to_string();
    }

    let (before_hash, hash_part) = match trimmed.find('#') {
        Some(idx) => (&trimmed[..idx], &trimmed[idx..]),
        None => (trimmed, ""),
    };

    static SORT_PARAM_RE: OnceLock<Regex> = OnceLock::new();
    let sort_re = SORT_PARAM_RE
        .get_or_init(|| Regex::new(r"(?i)([?&])sorting_setting=[^&]*").unwrap());
    if sort_re.is_match(before_hash) {
        let replaced = sort_re.replace(before_hash, "${1}sorting_setting=CHRONOLOGICAL");
        return format!("{}{}", replaced, hash_part);
    }

    let sep = if before_hash.contains('?') { "&" } else { "?" };
    format!("{}{}sorting_setting=CHRONOLOGICAL{}", before_hash, sep, hash_part)
}

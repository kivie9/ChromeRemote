use rand::seq::SliceRandom;
use rand::Rng;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchRuleInput {
    pub must_keywords: String,
    pub any_keywords: String,
    pub exclude_keywords: String,
    pub regex_pattern: String,
    pub ignore_accents: bool,
    pub reply_templates: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchOutcome {
    pub matched: bool,
    pub reason: String,
    pub matched_keywords: Vec<String>,
    pub sample_reply: Option<String>,
}

/// Chuẩn hóa chuỗi tiếng Việt: chữ thường, bỏ dấu thanh & dấu mũ, chuẩn hóa khoảng trắng.
pub fn normalize_vietnamese(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_was_space = true;

    for ch in input.to_lowercase().nfd() {
        // Bỏ dấu tổ hợp Unicode (combining diacritical marks)
        if ('\u{0300}'..='\u{036f}').contains(&ch) {
            continue;
        }
        let mapped = match ch {
            'đ' => 'd',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        if mapped == ' ' {
            if !last_was_space {
                out.push(' ');
                last_was_space = true;
            }
        } else {
            out.push(mapped);
            last_was_space = false;
        }
    }

    out.trim().to_string()
}

fn prepare_text(text: &str, ignore_accents: bool) -> String {
    if ignore_accents {
        normalize_vietnamese(text)
    } else {
        text.to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn parse_keyword_list(raw: &str) -> Vec<String> {
    raw.split([',', '\n', ';'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Kiểm tra xem nội dung bài viết có khớp với bộ quy tắc hay không.
pub fn evaluate_match(content: &str, rule: &MatchRuleInput) -> MatchOutcome {
    let haystack = prepare_text(content, rule.ignore_accents);
    if haystack.is_empty() {
        return MatchOutcome {
            matched: false,
            reason: "Nội dung bài viết trống".to_string(),
            matched_keywords: vec![],
            sample_reply: None,
        };
    }

    // 1. Kiểm tra từ khóa loại trừ (NOT)
    let excludes = parse_keyword_list(&rule.exclude_keywords);
    for ex in &excludes {
        let needle = prepare_text(ex, rule.ignore_accents);
        if !needle.is_empty() && haystack.contains(&needle) {
            return MatchOutcome {
                matched: false,
                reason: format!("Bị loại trừ bởi từ khóa: \"{}\"", ex),
                matched_keywords: vec![],
                sample_reply: None,
            };
        }
    }

    let mut matched_keywords: Vec<String> = Vec::new();

    // 2. Kiểm tra từ khóa bắt buộc (AND)
    let musts = parse_keyword_list(&rule.must_keywords);
    for m in &musts {
        let needle = prepare_text(m, rule.ignore_accents);
        if needle.is_empty() {
            continue;
        }
        if haystack.contains(&needle) {
            matched_keywords.push(m.clone());
        } else {
            return MatchOutcome {
                matched: false,
                reason: format!("Thiếu từ khóa bắt buộc: \"{}\"", m),
                matched_keywords,
                sample_reply: None,
            };
        }
    }

    // 3. Kiểm tra từ khóa tùy chọn (OR)
    let anys = parse_keyword_list(&rule.any_keywords);
    if !anys.is_empty() {
        let mut found_any = false;
        for a in &anys {
            let needle = prepare_text(a, rule.ignore_accents);
            if !needle.is_empty() && haystack.contains(&needle) {
                matched_keywords.push(a.clone());
                found_any = true;
            }
        }
        if !found_any {
            return MatchOutcome {
                matched: false,
                reason: "Không chứa từ khóa nào trong danh sách tùy chọn".to_string(),
                matched_keywords,
                sample_reply: None,
            };
        }
    }

    // 4. Kiểm tra Regex (nếu có)
    let regex_str = rule.regex_pattern.trim();
    if !regex_str.is_empty() {
        match Regex::new(regex_str) {
            Ok(re) => {
                let target = if rule.ignore_accents {
                    haystack.as_str()
                } else {
                    content
                };
                if let Some(m) = re.find(target) {
                    matched_keywords.push(format!("regex:{}", m.as_str()));
                } else {
                    return MatchOutcome {
                        matched: false,
                        reason: "Không khớp biểu thức chính quy (Regex)".to_string(),
                        matched_keywords,
                        sample_reply: None,
                    };
                }
            }
            Err(e) => {
                return MatchOutcome {
                    matched: false,
                    reason: format!("Biểu thức Regex không hợp lệ: {}", e),
                    matched_keywords,
                    sample_reply: None,
                };
            }
        }
    }

    // Nếu không cấu hình điều kiện nào cả thì không khớp để tránh bình luận bừa bãi
    if musts.is_empty() && anys.is_empty() && regex_str.is_empty() {
        return MatchOutcome {
            matched: false,
            reason: "Quy tắc chưa có từ khóa hoặc Regex nào".to_string(),
            matched_keywords: vec![],
            sample_reply: None,
        };
    }

    let sample_reply = pick_and_render_reply(&rule.reply_templates);
    MatchOutcome {
        matched: true,
        reason: format!("Khớp quy tắc ({} dấu hiệu)", matched_keywords.len()),
        matched_keywords,
        sample_reply,
    }
}

/// Chọn ngẫu nhiên 1 mẫu trả lời và xử lý cú pháp xoay vòng `{Lựa chọn 1|Lựa chọn 2|Lựa chọn 3}`.
pub fn pick_and_render_reply(templates: &[String]) -> Option<String> {
    let valid: Vec<&String> = templates.iter().filter(|t| !t.trim().is_empty()).collect();
    if valid.is_empty() {
        return None;
    }
    let mut rng = rand::thread_rng();
    let chosen = valid.choose(&mut rng)?;
    Some(render_spintax(chosen, &mut rng))
}

pub fn render_spintax<R: Rng>(template: &str, rng: &mut R) -> String {
    static SPINTAX_RE: OnceLock<Regex> = OnceLock::new();
    let re = SPINTAX_RE.get_or_init(|| Regex::new(r"\{([^{}]+)\}").expect("valid spintax regex"));
    let mut current = template.to_string();
    // Lặp tối đa 5 vòng để hỗ trợ spintax lồng nhau nhẹ nếu có
    for _ in 0..5 {
        if !re.is_match(&current) {
            break;
        }
        current = re
            .replace_all(&current, |caps: &regex::Captures| {
                let inner = &caps[1];
                let parts: Vec<&str> = inner.split('|').collect();
                parts.choose(rng).copied().unwrap_or(inner).to_string()
            })
            .to_string();
    }
    current.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_vietnamese() {
        assert_eq!(
            normalize_vietnamese("Cho em hỏi ĐỊA CHỈ ôn thi IELTS ở đâu tốt ạ?"),
            "cho em hoi dia chi on thi ielts o dau tot a?"
        );
    }

    #[test]
    fn test_match_exam_prep_rule() {
        let rule = MatchRuleInput {
            must_keywords: "ôn thi".to_string(),
            any_keywords: "ở đâu, chỗ nào, giới thiệu, xin review".to_string(),
            exclude_keywords: "tuyển dụng, thanh lý".to_string(),
            regex_pattern: "".to_string(),
            ignore_accents: true,
            reply_templates: vec![
                "{Chào bạn|Bạn ơi}, mình thấy trung tâm {ABC|XYZ} dạy rất ổn nhé!".to_string(),
            ],
        };

        let ok = evaluate_match("Mọi người ơi cho em hỏi on thi toeic cho nao uy tin ạ?", &rule);
        assert!(ok.matched);
        assert!(ok.sample_reply.is_some());

        let excluded = evaluate_match("Tuyển dụng giáo viên ôn thi ở đâu cũng được", &rule);
        assert!(!excluded.matched);

        let missing_any = evaluate_match("Hôm nay mình đi ôn thi mệt quá", &rule);
        assert!(!missing_any.matched);
    }

    #[test]
    fn test_spintax_rendering() {
        let mut rng = rand::thread_rng();
        let out = render_spintax("{Xin chào|Chào bạn}, {rất vui|mừng} được hỗ trợ!", &mut rng);
        assert!(!out.contains('{'));
        assert!(!out.contains('}'));
        assert!(out.contains("được hỗ trợ!"));
    }
}

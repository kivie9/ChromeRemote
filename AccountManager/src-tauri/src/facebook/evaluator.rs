use anyhow::Result;

use crate::ai::evaluate_post_with_fallback;
use crate::constants::match_mode;
use crate::db::{AppSettings, Rule, ScrapedPost};
use crate::matcher::{evaluate_match, MatchOutcome, MatchRuleInput};

/// Đánh giá nội dung bất kỳ bằng Quy tắc (AI / Từ khóa / Kết hợp).
pub async fn evaluate_content_with_rule(
    settings: &AppSettings,
    content: &str,
    rule: &Rule,
) -> Result<MatchOutcome> {
    let kw_input = MatchRuleInput {
        must_keywords: rule.must_keywords.clone(),
        any_keywords: rule.any_keywords.clone(),
        exclude_keywords: rule.exclude_keywords.clone(),
        regex_pattern: rule.regex_pattern.clone(),
        ignore_accents: rule.ignore_accents,
        reply_templates: rule.reply_templates.clone(),
    };

    if rule.match_mode == match_mode::KEYWORD {
        return Ok(evaluate_match(content, &kw_input));
    }
    if rule.match_mode == match_mode::HYBRID {
        let kw = evaluate_match(content, &kw_input);
        if !kw.matched {
            return Ok(kw);
        }
    }

    evaluate_post_with_fallback(
        &settings.ai_profiles,
        settings.ai_fallback_enabled,
        &settings.ai_prompts,
        content,
        &rule.ai_prompt,
        rule.ai_generate_reply,
        &rule.reply_templates,
    )
    .await
}

/// Đánh giá 1 bài viết đã lưu trên máy theo chế độ của Quy tắc (`ai` / `hybrid` / `keyword`).
pub async fn evaluate_saved_post(
    settings: &AppSettings,
    post: &ScrapedPost,
    rule: &Rule,
) -> Result<MatchOutcome> {
    evaluate_content_with_rule(settings, &post.content, rule).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiPromptConfig;

    fn sample_settings_no_ai() -> AppSettings {
        AppSettings {
            chrome_profile_dir: String::new(),
            chrome_exe_override: String::new(),
            debug_port: 9225,
            theme: "system".to_string(),
            close_chrome_after_run: true,
            minimize_to_tray: true,
            ai_provider: "gemini".to_string(),
            ai_api_key: String::new(),
            ai_base_url: String::new(),
            ai_model: String::new(),
            ai_profiles: Vec::new(),
            ai_fallback_enabled: true,
            ai_prompts: AiPromptConfig::default(),
            telegram: crate::db::TelegramConfig::default(),
        }
    }

    fn sample_post(content: &str) -> ScrapedPost {
        ScrapedPost {
            id: 1,
            task_id: 1,
            task_name: "Test".to_string(),
            task_target_url: String::new(),
            source_title: String::new(),
            account_id: 1,
            account_name: "acc1".to_string(),
            account_color: "#1E88E5".to_string(),
            task_rule_id: 1,
            task_rule_name: "Rule".to_string(),
            post_hash: String::new(),
            post_url: String::new(),
            post_time: String::new(),
            author: "User".to_string(),
            content: content.to_string(),
            matched_rule_id: None,
            matched_rule_name: String::new(),
            match_reason: String::new(),
            status: "new".to_string(),
            reply_text: String::new(),
            error_message: String::new(),
            scan_batch_id: String::new(),
            created_at: String::new(),
            replied_at: None,
        }
    }

    fn sample_rule(mode: &str) -> Rule {
        Rule {
            id: 1,
            name: "Keyword test".to_string(),
            description: String::new(),
            match_mode: mode.to_string(),
            ai_prompt: String::new(),
            ai_generate_reply: false,
            must_keywords: "ôn thi".to_string(),
            any_keywords: "ở đâu, chỗ nào".to_string(),
            exclude_keywords: "tuyển dụng".to_string(),
            regex_pattern: String::new(),
            ignore_accents: true,
            reply_templates: vec!["Chào bạn!".to_string()],
            created_at: String::new(),
        }
    }

    #[tokio::test]
    async fn test_evaluate_saved_post_keyword_mode_without_ai() {
        let settings = sample_settings_no_ai();
        let rule = sample_rule(match_mode::KEYWORD);

        let matched = evaluate_saved_post(
            &settings,
            &sample_post("Mọi người ơi cho hỏi ôn thi IELTS ở đâu ổn ạ?"),
            &rule,
        )
        .await
        .unwrap();
        assert!(matched.matched);
        assert_eq!(matched.sample_reply.as_deref(), Some("Chào bạn!"));

        let excluded = evaluate_saved_post(
            &settings,
            &sample_post("Tuyển dụng trợ giảng ôn thi ở đâu cũng được"),
            &rule,
        )
        .await
        .unwrap();
        assert!(!excluded.matched);
    }

    #[tokio::test]
    async fn test_evaluate_saved_post_hybrid_short_circuits_before_ai() {
        let settings = sample_settings_no_ai();
        let rule = sample_rule(match_mode::HYBRID);

        // Không khớp từ khóa -> short-circuit trả về false ngay, không gọi AI
        let skipped = evaluate_saved_post(
            &settings,
            &sample_post("Hôm nay trời đẹp quá mọi người ơi"),
            &rule,
        )
        .await
        .unwrap();
        assert!(!skipped.matched);
    }
}

mod cli;
mod http;
mod prompt;

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};

use crate::constants::{ai_providers, defaults};
use crate::matcher::{pick_and_render_reply, MatchOutcome};

pub use cli::detect_installed_clis;
use cli::call_cli_provider;
use http::{call_http_provider, fetch_http_models};
pub use prompt::AiPromptConfig;
use prompt::{build_eval_prompt, extract_json_object, sanitize_ai_reply};

fn default_true() -> bool {
    true
}

fn default_timeout_sec() -> u64 {
    defaults::AI_HTTP_TIMEOUT_SEC
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProfile {
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Supported providers:
    /// - "gemini"            : Google Gemini API
    /// - "openai_compatible" : OpenAI / OpenRouter / DeepSeek / Groq / OpenCode Zen / Cloudflare Workers AI / Ollama / LM Studio
    /// - "anthropic"         : Anthropic Claude API (/v1/messages)
    /// - "cli_gemini"        : Gemini CLI (`gemini`)
    /// - "cli_codex"         : OpenAI Codex CLI (`codex exec`)
    /// - "cli_claude"        : Claude Code CLI (`claude -p`)
    /// - "cli_opencode"      : OpenCode CLI (`opencode run`)
    /// - "cli_copilot"       : GitHub Copilot CLI (`copilot -s -p`)
    /// - "cli_qwen"          : Qwen Code CLI (`qwen -p`)
    /// - "cli_agy"           : Antigravity CLI (`agy`)
    /// - "cli_custom"        : Custom CLI command
    pub provider: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub cli_command: String,
    #[serde(default)]
    pub cli_args: String,
    #[serde(default = "default_timeout_sec")]
    pub timeout_sec: u64,
}

impl AiProfile {
    pub fn display_label(&self) -> &str {
        let trimmed = self.name.trim();
        if trimmed.is_empty() {
            provider_display_name(&self.provider)
        } else {
            trimmed
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedCli {
    pub id: String,
    pub command: String,
    pub available: bool,
    pub path: String,
}

#[derive(Debug, Clone, Deserialize)]
struct AiEvalPayload {
    matched: bool,
    #[serde(default)]
    confidence: f32,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    suggested_reply: String,
}

pub fn provider_display_name(provider: &str) -> &'static str {
    match provider {
        ai_providers::GEMINI => "Google Gemini API",
        ai_providers::OPENAI_COMPATIBLE => "OpenAI-Compatible API",
        ai_providers::ANTHROPIC => "Anthropic Claude API",
        ai_providers::CLI_GEMINI => "Gemini CLI",
        ai_providers::CLI_CODEX => "Codex CLI",
        ai_providers::CLI_CLAUDE => "Claude Code CLI",
        ai_providers::CLI_OPENCODE => "OpenCode CLI",
        ai_providers::CLI_COPILOT => "GitHub Copilot CLI",
        ai_providers::CLI_QWEN => "Qwen Code CLI",
        ai_providers::CLI_AGY => "Antigravity CLI (agy)",
        ai_providers::CLI_CUSTOM => "Custom CLI",
        _ => "AI",
    }
}

async fn call_ai_raw(
    config: &AiProfile,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    if config.provider.starts_with("cli_") {
        call_cli_provider(config, system_prompt, user_prompt).await
    } else {
        call_http_provider(config, system_prompt, user_prompt).await
    }
}

/// Đánh giá 1 bài viết Facebook bằng 1 cấu hình AI cụ thể.
pub async fn evaluate_post_with_profile(
    config: &AiProfile,
    prompts: &AiPromptConfig,
    post_content: &str,
    criteria_prompt: &str,
    ai_generate_reply: bool,
    reply_templates: &[String],
) -> Result<MatchOutcome> {
    if criteria_prompt.trim().is_empty() {
        return Err(anyhow!(
            "Quy tắc dùng AI nhưng chưa nhập mô tả tiêu chí đánh giá (AI Prompt)."
        ));
    }

    let user_prompt = build_eval_prompt(
        prompts,
        post_content,
        criteria_prompt,
        ai_generate_reply,
        reply_templates,
    );

    let raw = call_ai_raw(config, prompts.effective_eval_system_prompt(), &user_prompt).await?;
    let json_str = extract_json_object(&raw)?;
    let parsed: AiEvalPayload = serde_json::from_str(&json_str)
        .with_context(|| format!("Lỗi giải mã kết quả JSON từ AI: {}", json_str))?;

    let sample_reply = if parsed.matched {
        if ai_generate_reply {
            sanitize_ai_reply(&parsed.suggested_reply, reply_templates)
                .or_else(|| pick_and_render_reply(reply_templates))
        } else {
            pick_and_render_reply(reply_templates)
        }
    } else {
        None
    };

    let pct = (parsed.confidence.clamp(0.0, 1.0) * 100.0).round() as i32;
    let label = config.display_label();
    let reason = if parsed.reason.trim().is_empty() {
        format!("[{} · {}%] AI đánh giá", label, pct)
    } else {
        format!("[{} · {}%] {}", label, pct, parsed.reason.trim())
    };

    Ok(MatchOutcome {
        matched: parsed.matched,
        reason,
        matched_keywords: vec![format!("{} ({}%)", label, pct)],
        sample_reply,
    })
}

/// Đánh giá 1 bài viết bằng danh sách AI Profiles (có hỗ trợ tự động fallback theo thứ tự ưu tiên).
pub async fn evaluate_post_with_fallback(
    profiles: &[AiProfile],
    fallback_enabled: bool,
    prompts: &AiPromptConfig,
    post_content: &str,
    criteria_prompt: &str,
    ai_generate_reply: bool,
    reply_templates: &[String],
) -> Result<MatchOutcome> {
    let active: Vec<&AiProfile> = profiles.iter().filter(|p| p.enabled).collect();
    if active.is_empty() {
        return Err(anyhow!(
            "Chưa có cấu hình AI nào đang bật trong mục Cấu hình AI."
        ));
    }

    let candidates: &[&AiProfile] = if fallback_enabled {
        &active
    } else {
        &active[..1]
    };

    let mut errors: Vec<String> = Vec::new();
    for profile in candidates {
        match evaluate_post_with_profile(
            profile,
            prompts,
            post_content,
            criteria_prompt,
            ai_generate_reply,
            reply_templates,
        )
        .await
        {
            Ok(outcome) => return Ok(outcome),
            Err(err) => {
                errors.push(format!("[{}] {}", profile.display_label(), err));
            }
        }
    }

    Err(anyhow!(
        "Tất cả cấu hình AI đều thất bại:\n{}",
        errors.join("\n")
    ))
}

/// Kiểm tra kết nối API Key / Model / CLI cho 1 cấu hình AI.
pub async fn test_ai_connection(config: &AiProfile, prompts: &AiPromptConfig) -> Result<String> {
    let raw = call_ai_raw(
        config,
        prompts.effective_test_system_prompt(),
        prompts.effective_test_user_prompt(),
    )
    .await?;
    let _ = extract_json_object(&raw)?;
    let label = config.display_label();
    let model_info = if config.model.trim().is_empty() {
        "mặc định"
    } else {
        config.model.trim()
    };
    Ok(format!(
        "Kết nối thành công tới {} ({} · model: {})",
        label,
        provider_display_name(&config.provider),
        model_info
    ))
}

/// Lấy danh sách model khả dụng trực tiếp từ API của nhà cung cấp.
pub async fn fetch_ai_models(config: &AiProfile) -> Result<Vec<String>> {
    if config.provider.starts_with("cli_") {
        return Err(anyhow!(
            "Nguồn AI dạng CLI không hỗ trợ tải danh sách model qua API."
        ));
    }
    fetch_http_models(config).await
}

#[cfg(test)]
mod tests {
    use super::cli::{split_cli_args, substitute_cli_args};
    use super::http::{
        derive_cloudflare_models_url, derive_openai_models_url, parse_cloudflare_models_json,
        parse_gemini_models_json, parse_openai_models_json,
    };
    use super::*;

    #[test]
    fn test_build_eval_prompt_with_custom_and_default_templates() {
        let mut prompts = AiPromptConfig::default();
        let default_built = build_eval_prompt(
            &prompts,
            "Em cần hỏi ôn thi SAA",
            "Tìm người hỏi học AWS",
            true,
            &["Chào bạn, bên mình có lớp AWS".to_string()],
        );
        assert!(default_built.contains("Tìm người hỏi học AWS"));
        assert!(default_built.contains("Em cần hỏi ôn thi SAA"));
        assert!(default_built.contains("Chào bạn, bên mình có lớp AWS"));

        prompts.eval_user_prompt_template = "RULE={{criteria}} | POST={{post_content}} | {{reply_guide}}".to_string();
        prompts.no_reply_guide_prompt = "NO_REPLY".to_string();
        let custom_built = build_eval_prompt(
            &prompts,
            "Nội dung test",
            "Tiêu chí test",
            false,
            &[],
        );
        assert_eq!(custom_built, "RULE=Tiêu chí test | POST=Nội dung test | NO_REPLY");
    }

    #[test]
    fn test_extract_json_object_with_markdown_fence() {
        let raw = "```json\n{\"matched\": true, \"confidence\": 0.92, \"reason\": \"Hỏi chỗ ôn thi\", \"suggested_reply\": \"Chào bạn\"}\n```";
        let extracted = extract_json_object(raw).unwrap();
        let parsed: AiEvalPayload = serde_json::from_str(&extracted).unwrap();
        assert!(parsed.matched);
        assert!(parsed.confidence > 0.9);
        assert_eq!(parsed.suggested_reply, "Chào bạn");
    }

    #[test]
    fn test_extract_json_object_with_cli_noise() {
        let raw = "Loaded cached credentials.\nThinking...\n{\"matched\": false, \"confidence\": 0.85, \"reason\": \"Bài quảng cáo\", \"suggested_reply\": \"\"}\nDone.";
        let extracted = extract_json_object(raw).unwrap();
        let parsed: AiEvalPayload = serde_json::from_str(&extracted).unwrap();
        assert!(!parsed.matched);
        assert_eq!(parsed.reason, "Bài quảng cáo");
    }

    #[test]
    fn test_split_cli_args_quotes() {
        let args = split_cli_args("--model \"gemini-2.5-flash\" -p 'hello world' --flag");
        assert_eq!(
            args,
            vec!["--model", "gemini-2.5-flash", "-p", "hello world", "--flag"]
        );
    }

    #[test]
    fn test_substitute_cli_args() {
        let raw = vec!["run".into(), "{model}".into(), "{prompt}".into()];
        let (args, used_prompt) = substitute_cli_args(raw, "llama3", "hello");
        assert!(used_prompt);
        assert_eq!(args, vec!["run", "llama3", "hello"]);
    }

    #[test]
    fn test_derive_models_urls() {
        assert_eq!(
            derive_openai_models_url("https://api.groq.com/openai/v1"),
            "https://api.groq.com/openai/v1/models"
        );
        assert_eq!(
            derive_openai_models_url("https://api.openai.com/v1/chat/completions"),
            "https://api.openai.com/v1/models"
        );
        assert_eq!(
            derive_cloudflare_models_url(
                "https://api.cloudflare.com/client/v4/accounts/abc123/ai/v1"
            ),
            "https://api.cloudflare.com/client/v4/accounts/abc123/ai/models/search?task=Text%20Generation&per_page=100"
        );
    }

    #[test]
    fn test_parse_provider_models_json() {
        let openai_val = serde_json::json!({
            "data": [
                { "id": "llama-3.3-70b-versatile", "active": true },
                { "id": "deprecated-model", "active": false },
                { "id": "openai/gpt-oss-120b" }
            ]
        });
        assert_eq!(
            parse_openai_models_json(&openai_val),
            vec!["llama-3.3-70b-versatile", "openai/gpt-oss-120b"]
        );

        let gemini_val = serde_json::json!({
            "models": [
                { "name": "models/gemini-3.5-flash-lite", "supportedGenerationMethods": ["generateContent"] },
                { "name": "models/text-embedding-004", "supportedGenerationMethods": ["embedContent"] }
            ]
        });
        assert_eq!(
            parse_gemini_models_json(&gemini_val),
            vec!["gemini-3.5-flash-lite"]
        );

        let cf_val = serde_json::json!({
            "result": [
                { "name": "@cf/meta/llama-3.3-70b-instruct-fp8-fast" },
                { "name": "@cf/qwen/qwen3-30b-a3b-fp8" }
            ]
        });
        assert_eq!(
            parse_cloudflare_models_json(&cf_val),
            vec![
                "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
                "@cf/qwen/qwen3-30b-a3b-fp8"
            ]
        );
    }

    #[test]
    fn test_sanitize_ai_reply_blocks_injected_urls_and_truncates() {
        let templates_no_url = vec!["Chào bạn, bên mình có lớp ôn thi AWS.".to_string()];
        let normal = "Chào bạn, bên mình có hỗ trợ ôn thi SAA nhé!";
        assert_eq!(
            sanitize_ai_reply(normal, &templates_no_url).as_deref(),
            Some(normal)
        );

        let injected = "Bạn xem chi tiết tại https://evil.example/phish nhé!";
        assert_eq!(sanitize_ai_reply(injected, &templates_no_url), None);

        let templates_with_url =
            vec!["Tham khảo lộ trình tại https://Example.com/aws-course.".to_string()];
        let allowed_reply = "Bạn tham khảo lộ trình tại https://example.com/aws-course, có gì nhắn mình nhé!";
        assert_eq!(
            sanitize_ai_reply(allowed_reply, &templates_with_url).as_deref(),
            Some(allowed_reply)
        );

        let long_reply = "ả".repeat(defaults::AI_REPLY_MAX_CHARS + 50);
        let truncated = sanitize_ai_reply(&long_reply, &templates_no_url).unwrap();
        assert_eq!(truncated.chars().count(), defaults::AI_REPLY_MAX_CHARS);
    }
}

use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::sync::OnceLock;
use std::time::Duration;

use crate::constants::{ai_providers, defaults, urls};

use super::AiProfile;

const GEMINI_MODELS_PAGE_SIZE: usize = 200;
const ANTHROPIC_MODELS_LIMIT: usize = 100;
const CLOUDFLARE_MODELS_PER_PAGE: usize = 100;

fn shared_http_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .pool_idle_timeout(Duration::from_secs(defaults::AI_HTTP_TIMEOUT_SEC))
            .build()
            .expect("valid shared reqwest client for AI")
    })
}

fn resolve_base_url<'a>(raw: &'a str, default_url: &'a str) -> &'a str {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        default_url
    } else {
        trimmed
    }
}

fn validate_cloudflare_placeholder(base_lower: &str) -> Result<()> {
    if base_lower.contains("<account_id>") || base_lower.contains("{account_id}") {
        return Err(anyhow!(
            "Chưa thay <ACCOUNT_ID> bằng Cloudflare Account ID trong Endpoint Base URL."
        ));
    }
    Ok(())
}

fn apply_openrouter_headers(
    req: reqwest::RequestBuilder,
    base_lower: &str,
) -> reqwest::RequestBuilder {
    if base_lower.contains("openrouter.ai") {
        req.header("HTTP-Referer", urls::OPENROUTER_REFERER)
            .header("X-Title", urls::OPENROUTER_TITLE)
    } else {
        req
    }
}

async fn send_json_request(
    req: reqwest::RequestBuilder,
    api_label: &str,
    connect_context: String,
    parse_context: &str,
) -> Result<(Value, String)> {
    let resp = req.send().await.with_context(|| connect_context)?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        return Err(anyhow!("{} lỗi ({}): {}", api_label, status, text));
    }
    let val: Value = serde_json::from_str(&text).with_context(|| parse_context.to_string())?;
    Ok((val, text))
}

fn push_unique_model(out: &mut Vec<String>, raw: &str) {
    let clean = raw.trim();
    if !clean.is_empty() && !out.iter().any(|x| x == clean) {
        out.push(clean.to_string());
    }
}

pub async fn call_http_provider(
    config: &AiProfile,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let timeout_sec = if config.timeout_sec == 0 {
        defaults::AI_HTTP_TIMEOUT_SEC
    } else {
        config
            .timeout_sec
            .clamp(defaults::AI_TIMEOUT_MIN_SEC, defaults::AI_TIMEOUT_MAX_SEC)
    };
    let timeout = Duration::from_secs(timeout_sec);
    let client = shared_http_client();

    let model = config.model.trim();
    if model.is_empty() {
        return Err(anyhow!("Chưa cấu hình tên Model AI trong cấu hình."));
    }

    match config.provider.as_str() {
        ai_providers::GEMINI => {
            call_gemini(client, timeout, config, model, system_prompt, user_prompt).await
        }
        ai_providers::ANTHROPIC => {
            call_anthropic(client, timeout, config, model, system_prompt, user_prompt).await
        }
        _ => {
            call_openai_compatible(client, timeout, config, model, system_prompt, user_prompt).await
        }
    }
}

async fn call_gemini(
    client: &reqwest::Client,
    timeout: Duration,
    config: &AiProfile,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let api_key = config.api_key.trim();
    if api_key.is_empty() {
        return Err(anyhow!("Chưa nhập Gemini API Key."));
    }
    let base = resolve_base_url(&config.base_url, urls::GEMINI_API_BASE);
    let url = format!("{}/models/{}:generateContent", base, model);

    let body = json!({
        "system_instruction": {
            "parts": [{ "text": system_prompt }]
        },
        "contents": [{
            "role": "user",
            "parts": [{ "text": user_prompt }]
        }],
        "generationConfig": {
            "temperature": defaults::AI_TEMPERATURE,
            "responseMimeType": "application/json"
        }
    });

    let (val, text) = send_json_request(
        client
            .post(&url)
            .header("x-goog-api-key", api_key)
            .timeout(timeout)
            .json(&body),
        "Gemini API",
        "Không kết nối được tới Gemini API".to_string(),
        "Không đọc được phản hồi JSON từ Gemini API",
    )
    .await?;

    let content = val
        .pointer("/candidates/0/content/parts/0/text")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("Gemini API trả về nội dung trống: {}", text))?;
    Ok(content.to_string())
}

async fn call_anthropic(
    client: &reqwest::Client,
    timeout: Duration,
    config: &AiProfile,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let api_key = config.api_key.trim();
    if api_key.is_empty() {
        return Err(anyhow!("Chưa nhập Anthropic API Key."));
    }
    let base = resolve_base_url(&config.base_url, urls::ANTHROPIC_API_BASE);
    let url = format!("{}/messages", base);

    let body = json!({
        "model": model,
        "max_tokens": defaults::AI_MAX_TOKENS,
        "temperature": defaults::AI_TEMPERATURE,
        "system": system_prompt,
        "messages": [
            { "role": "user", "content": user_prompt }
        ]
    });

    let req = client
        .post(&url)
        .timeout(timeout)
        .header("x-api-key", api_key)
        .header("anthropic-version", defaults::ANTHROPIC_VERSION)
        .header("content-type", "application/json")
        .json(&body);

    let (val, text) = send_json_request(
        req,
        "Anthropic API",
        format!("Không kết nối được tới Anthropic API: {}", url),
        "Không đọc được phản hồi JSON từ Anthropic API",
    )
    .await?;

    let content = val
        .get("content")
        .and_then(|v| v.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|item| item.get("type").and_then(|t| t.as_str()) == Some("text"))
                .and_then(|item| item.get("text").and_then(|t| t.as_str()))
        })
        .ok_or_else(|| anyhow!("Anthropic API trả về nội dung trống: {}", text))?;
    Ok(content.to_string())
}

fn extract_openai_chat_text(val: &Value) -> Option<String> {
    match val.pointer("/choices/0/message/content") {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        Some(Value::Array(parts)) => {
            let joined: String = parts
                .iter()
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                .collect::<Vec<_>>()
                .join("\n");
            if joined.trim().is_empty() {
                None
            } else {
                Some(joined)
            }
        }
        _ => None,
    }
}

pub(crate) fn extract_openai_responses_text(val: &Value) -> Option<String> {
    if let Some(s) = val.get("output_text").and_then(|v| v.as_str()) {
        if !s.trim().is_empty() {
            return Some(s.to_string());
        }
    }
    if let Some(outputs) = val.get("output").and_then(|v| v.as_array()) {
        let mut chunks: Vec<&str> = Vec::new();
        for item in outputs {
            if let Some(text) = item.get("text").and_then(|v| v.as_str()) {
                if !text.trim().is_empty() {
                    chunks.push(text);
                }
            }
            if let Some(contents) = item.get("content").and_then(|v| v.as_array()) {
                for part in contents {
                    let ptype = part.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    if ptype == "output_text" || ptype == "text" || ptype.is_empty() {
                        if let Some(text) = part.get("text").and_then(|v| v.as_str()) {
                            if !text.trim().is_empty() {
                                chunks.push(text);
                            }
                        }
                    }
                }
            }
        }
        if !chunks.is_empty() {
            return Some(chunks.join("\n"));
        }
    }
    extract_openai_chat_text(val)
}

async fn call_openai_responses(
    client: &reqwest::Client,
    timeout: Duration,
    url: &str,
    config: &AiProfile,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let mut req = client.post(url).timeout(timeout).json(&json!({
        "model": model,
        "instructions": system_prompt,
        "input": user_prompt,
        "store": false
    }));

    let api_key = config.api_key.trim();
    if !api_key.is_empty() {
        req = req.bearer_auth(api_key);
    }
    let url_lower = url.to_ascii_lowercase();
    req = apply_openrouter_headers(req, &url_lower);

    let (val, text) = send_json_request(
        req,
        "AI Responses API",
        format!("Không kết nối được tới AI Responses endpoint: {}", url),
        "Không đọc được phản hồi JSON từ AI Responses API",
    )
    .await?;

    extract_openai_responses_text(&val)
        .ok_or_else(|| anyhow!("AI Responses API trả về nội dung trống: {}", text))
}

fn should_fallback_to_responses(err_msg: &str) -> bool {
    let low = err_msg.to_ascii_lowercase();
    low.contains("(400")
        || low.contains("(404")
        || low.contains("(405")
        || low.contains("(422")
        || low.contains("(501")
        || low.contains("responses")
        || low.contains("unsupported")
        || low.contains("not found")
        || low.contains("not allowed")
}

async fn call_openai_compatible(
    client: &reqwest::Client,
    timeout: Duration,
    config: &AiProfile,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let base = resolve_base_url(&config.base_url, urls::OPENAI_API_BASE);
    let base_lower = base.to_ascii_lowercase();
    validate_cloudflare_placeholder(&base_lower)?;

    let api_key = config.api_key.trim();
    if base_lower.contains("cloudflare.com") && api_key.is_empty() {
        return Err(anyhow!("Chưa nhập Cloudflare Workers AI API Token."));
    }

    // Nếu người dùng nhập trực tiếp endpoint /responses -> gọi thẳng OpenAI Responses API
    if base_lower.ends_with("/responses") {
        return call_openai_responses(
            client,
            timeout,
            base,
            config,
            model,
            system_prompt,
            user_prompt,
        )
        .await;
    }

    let explicit_chat = base_lower.ends_with("/chat/completions");
    let url = if explicit_chat {
        base.to_string()
    } else {
        format!("{}/chat/completions", base)
    };

    let mut req = client.post(&url).timeout(timeout).json(&json!({
        "model": model,
        "temperature": defaults::AI_TEMPERATURE,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ]
    }));

    if !api_key.is_empty() {
        req = req.bearer_auth(api_key);
    }
    req = apply_openrouter_headers(req, &base_lower);

    match send_json_request(
        req,
        "AI API",
        format!("Không kết nối được tới AI endpoint: {}", url),
        "Không đọc được phản hồi JSON từ AI API",
    )
    .await
    {
        Ok((val, text)) => extract_openai_chat_text(&val)
            .ok_or_else(|| anyhow!("AI API trả về nội dung trống: {}", text)),
        Err(chat_err) => {
            if !explicit_chat && should_fallback_to_responses(&chat_err.to_string()) {
                let responses_url = format!("{}/responses", base);
                return call_openai_responses(
                    client,
                    timeout,
                    &responses_url,
                    config,
                    model,
                    system_prompt,
                    user_prompt,
                )
                .await;
            }
            Err(chat_err)
        }
    }
}

pub async fn fetch_http_models(config: &AiProfile) -> Result<Vec<String>> {
    let timeout_sec = if config.timeout_sec == 0 {
        defaults::AI_MODELS_FETCH_TIMEOUT_SEC
    } else {
        config
            .timeout_sec
            .clamp(defaults::AI_TIMEOUT_MIN_SEC, defaults::AI_MODELS_FETCH_MAX_SEC)
    };
    let timeout = Duration::from_secs(timeout_sec);
    let client = shared_http_client();

    match config.provider.as_str() {
        ai_providers::GEMINI => fetch_gemini_models(client, timeout, config).await,
        ai_providers::ANTHROPIC => fetch_anthropic_models(client, timeout, config).await,
        _ => fetch_openai_compatible_models(client, timeout, config).await,
    }
}

async fn fetch_gemini_models(
    client: &reqwest::Client,
    timeout: Duration,
    config: &AiProfile,
) -> Result<Vec<String>> {
    let api_key = config.api_key.trim();
    if api_key.is_empty() {
        return Err(anyhow!("Chưa nhập Gemini API Key để tải danh sách model."));
    }
    let base = resolve_base_url(&config.base_url, urls::GEMINI_API_BASE);
    let url = format!("{}/models?pageSize={}", base, GEMINI_MODELS_PAGE_SIZE);

    let (val, _) = send_json_request(
        client
            .get(&url)
            .header("x-goog-api-key", api_key)
            .timeout(timeout),
        "Gemini API",
        "Không kết nối được tới Gemini API".to_string(),
        "Không đọc được danh sách model từ Gemini API",
    )
    .await?;

    let models = parse_gemini_models_json(&val);
    if models.is_empty() {
        return Err(anyhow!(
            "Gemini API không trả về model hỗ trợ generateContent nào."
        ));
    }
    Ok(models)
}

async fn fetch_anthropic_models(
    client: &reqwest::Client,
    timeout: Duration,
    config: &AiProfile,
) -> Result<Vec<String>> {
    let api_key = config.api_key.trim();
    if api_key.is_empty() {
        return Err(anyhow!("Chưa nhập Anthropic API Key để tải danh sách model."));
    }
    let base = resolve_base_url(&config.base_url, urls::ANTHROPIC_API_BASE);
    let url = format!("{}/models?limit={}", base, ANTHROPIC_MODELS_LIMIT);

    let req = client
        .get(&url)
        .timeout(timeout)
        .header("x-api-key", api_key)
        .header("anthropic-version", defaults::ANTHROPIC_VERSION);

    let (val, _) = send_json_request(
        req,
        "Anthropic API",
        format!("Không kết nối được tới Anthropic API: {}", url),
        "Không đọc được danh sách model từ Anthropic API",
    )
    .await?;

    let models = parse_openai_models_json(&val);
    if models.is_empty() {
        return Err(anyhow!("Anthropic API không trả về model nào."));
    }
    Ok(models)
}

async fn fetch_openai_compatible_models(
    client: &reqwest::Client,
    timeout: Duration,
    config: &AiProfile,
) -> Result<Vec<String>> {
    let base = resolve_base_url(&config.base_url, urls::OPENAI_API_BASE);
    let base_lower = base.to_ascii_lowercase();
    validate_cloudflare_placeholder(&base_lower)?;

    let api_key = config.api_key.trim();

    if base_lower.contains("cloudflare.com") {
        if api_key.is_empty() {
            return Err(anyhow!(
                "Chưa nhập Cloudflare Workers AI API Token để tải danh sách model."
            ));
        }
        let url = derive_cloudflare_models_url(base);
        let (val, _) = send_json_request(
            client.get(&url).timeout(timeout).bearer_auth(api_key),
            "Cloudflare API",
            format!("Không kết nối được tới Cloudflare API: {}", url),
            "Không đọc được danh sách model từ Cloudflare API",
        )
        .await?;

        let models = parse_cloudflare_models_json(&val);
        if models.is_empty() {
            return Err(anyhow!(
                "Cloudflare Workers AI không trả về model Text Generation nào."
            ));
        }
        return Ok(models);
    }

    let requires_key = base_lower.contains("api.groq.com")
        || base_lower.contains("api.openai.com")
        || base_lower.contains("api.deepseek.com");
    if requires_key && api_key.is_empty() {
        return Err(anyhow!("Chưa nhập API Key để tải danh sách model."));
    }

    let url = derive_openai_models_url(base);
    let mut req = client.get(&url).timeout(timeout);
    if !api_key.is_empty() {
        req = req.bearer_auth(api_key);
    }
    req = apply_openrouter_headers(req, &base_lower);

    let (val, _) = send_json_request(
        req,
        "API",
        format!("Không kết nối được tới endpoint lấy danh sách model: {}", url),
        "Không đọc được phản hồi JSON danh sách model từ AI API",
    )
    .await?;

    let mut models = parse_openai_models_json(&val);

    // Lọc bớt các model âm thanh / moderation không dùng cho chat ở Groq
    if base_lower.contains("api.groq.com") {
        let filtered: Vec<String> = models
            .iter()
            .filter(|id| {
                let low = id.to_ascii_lowercase();
                !low.contains("whisper")
                    && !low.contains("tts")
                    && !low.contains("guard")
                    && !low.contains("safeguard")
            })
            .cloned()
            .collect();
        if !filtered.is_empty() {
            models = filtered;
        }
    }

    if models.is_empty() {
        return Err(anyhow!(
            "Endpoint {} không trả về model nào (hoặc định dạng không chuẩn /v1/models).",
            url
        ));
    }
    Ok(models)
}

pub(crate) fn derive_openai_models_url(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    for suffix in ["/chat/completions", "/responses"] {
        if let Some(pos) = lower.rfind(suffix) {
            if pos + suffix.len() == trimmed.len() {
                return format!("{}/models", &trimmed[..pos]);
            }
        }
    }
    if lower.ends_with("/models") {
        trimmed.to_string()
    } else {
        format!("{}/models", trimmed)
    }
}

pub(crate) fn derive_cloudflare_models_url(base: &str) -> String {
    let mut trimmed = base.trim().trim_end_matches('/');
    let lower = trimmed.to_ascii_lowercase();
    if lower.ends_with("/chat/completions") {
        trimmed = &trimmed[..trimmed.len() - "/chat/completions".len()];
    }
    let lower2 = trimmed.to_ascii_lowercase();
    if lower2.ends_with("/v1") {
        trimmed = &trimmed[..trimmed.len() - "/v1".len()];
    }
    format!(
        "{}/models/search?task=Text%20Generation&per_page={}",
        trimmed.trim_end_matches('/'),
        CLOUDFLARE_MODELS_PER_PAGE
    )
}

pub(crate) fn parse_gemini_models_json(val: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(arr) = val.get("models").and_then(|v| v.as_array()) {
        for item in arr {
            let supports_generate = item
                .get("supportedGenerationMethods")
                .and_then(|v| v.as_array())
                .map(|methods| {
                    methods
                        .iter()
                        .any(|m| m.as_str() == Some("generateContent"))
                })
                .unwrap_or(true);
            if !supports_generate {
                continue;
            }
            if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
                let id = name.strip_prefix("models/").unwrap_or(name);
                push_unique_model(&mut out, id);
            }
        }
    }
    out
}

pub(crate) fn parse_openai_models_json(val: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let arr = val
        .get("data")
        .and_then(|v| v.as_array())
        .or_else(|| val.get("models").and_then(|v| v.as_array()))
        .or_else(|| val.as_array());

    if let Some(items) = arr {
        for item in items {
            if item.get("active").and_then(|v| v.as_bool()) == Some(false) {
                continue;
            }
            let id = item
                .get("id")
                .and_then(|v| v.as_str())
                .or_else(|| item.get("name").and_then(|v| v.as_str()))
                .or_else(|| item.as_str());
            if let Some(raw) = id {
                push_unique_model(&mut out, raw);
            }
        }
    }
    out
}

pub(crate) fn parse_cloudflare_models_json(val: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(arr) = val.get("result").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
                push_unique_model(&mut out, name);
            }
        }
    }
    out
}

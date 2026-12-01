use anyhow::Result;
use rusqlite::params;
use std::collections::HashMap;

use crate::ai::{provider_display_name, AiProfile, AiPromptConfig};
use crate::constants::{ai_providers, defaults, setting_keys, telegram_target_type, urls};
use crate::profiles::default_chrome_profile_dir;
use crate::secrets::{decrypt_secret, encrypt_secret};

use super::models::{AppSettings, TelegramConfig};
use super::Database;

fn normalize_telegram_target_type(raw: &str, topic_id: &str) -> String {
    match raw.trim() {
        telegram_target_type::CHAT => telegram_target_type::CHAT.to_string(),
        telegram_target_type::TOPIC => telegram_target_type::TOPIC.to_string(),
        telegram_target_type::CHANNEL_COMMENT => {
            telegram_target_type::CHANNEL_COMMENT.to_string()
        }
        "" if !topic_id.trim().is_empty() => telegram_target_type::TOPIC.to_string(),
        _ => telegram_target_type::CHAT.to_string(),
    }
}

fn bool_to_str(val: bool) -> String {
    if val { "true" } else { "false" }.to_string()
}

impl Database {
    /// Tải cài đặt với thư mục `ChromeProfile` mặc định tự động nhận diện.
    pub fn get_default_settings(&self) -> Result<AppSettings> {
        let default_dir = default_chrome_profile_dir().to_string_lossy().to_string();
        self.get_settings(&default_dir)
    }

    pub fn get_settings(&self, default_profile_dir: &str) -> Result<AppSettings> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let map: HashMap<String, String> = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<std::result::Result<HashMap<_, _>, _>>()?;

        let get = |k: &str, default: &str| -> String {
            map.get(k)
                .cloned()
                .unwrap_or_else(|| default.to_string())
        };

        let ai_provider = get(setting_keys::AI_PROVIDER, ai_providers::GEMINI);
        let ai_api_key = decrypt_secret(&get(setting_keys::AI_API_KEY, ""));
        let ai_base_url = get(setting_keys::AI_BASE_URL, urls::GEMINI_API_BASE);
        let ai_model = get(setting_keys::AI_MODEL, defaults::AI_MODEL);
        let ai_profiles_raw = get(setting_keys::AI_PROFILES, "");
        let mut ai_profiles: Vec<AiProfile> = if ai_profiles_raw.trim().is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(&ai_profiles_raw).unwrap_or_default()
        };
        for p in &mut ai_profiles {
            p.api_key = decrypt_secret(&p.api_key);
        }

        if ai_profiles.is_empty() {
            ai_profiles.push(AiProfile {
                id: defaults::AI_PROFILE_DEFAULT_ID.to_string(),
                name: provider_display_name(&ai_provider).to_string(),
                enabled: true,
                provider: ai_provider.clone(),
                api_key: ai_api_key.clone(),
                base_url: ai_base_url.clone(),
                model: ai_model.clone(),
                cli_command: String::new(),
                cli_args: String::new(),
                timeout_sec: defaults::AI_HTTP_TIMEOUT_SEC,
            });
        }

        let ai_fallback_enabled = get(setting_keys::AI_FALLBACK_ENABLED, "true") == "true";
        let ai_prompts_raw = get(setting_keys::AI_PROMPTS, "");
        let ai_prompts: AiPromptConfig = if ai_prompts_raw.trim().is_empty() {
            AiPromptConfig::default()
        } else {
            serde_json::from_str(&ai_prompts_raw).unwrap_or_default()
        };
        let telegram_topic_id = get(setting_keys::TELEGRAM_TOPIC_ID, "");
        let telegram_reply_to_message_id = get(setting_keys::TELEGRAM_REPLY_TO_MESSAGE_ID, "");
        let telegram_target_type = normalize_telegram_target_type(
            map.get(setting_keys::TELEGRAM_TARGET_TYPE)
                .map(String::as_str)
                .unwrap_or(""),
            &telegram_topic_id,
        );
        let telegram = TelegramConfig {
            enabled: get(setting_keys::TELEGRAM_ENABLED, "false") == "true",
            bot_token: decrypt_secret(&get(setting_keys::TELEGRAM_BOT_TOKEN, "")),
            target_type: telegram_target_type,
            chat_id: get(setting_keys::TELEGRAM_CHAT_ID, ""),
            topic_id: telegram_topic_id,
            reply_to_message_id: telegram_reply_to_message_id,
            notify_on_task_complete: get(setting_keys::TELEGRAM_NOTIFY_TASK_COMPLETE, "true")
                == "true",
            notify_on_task_error: get(setting_keys::TELEGRAM_NOTIFY_TASK_ERROR, "true") == "true",
        };
        let default_port_str = defaults::DEBUG_PORT.to_string();

        Ok(AppSettings {
            chrome_profile_dir: get(setting_keys::CHROME_PROFILE_DIR, default_profile_dir),
            chrome_exe_override: get(setting_keys::CHROME_EXE_OVERRIDE, ""),
            debug_port: get(setting_keys::DEBUG_PORT, &default_port_str)
                .parse()
                .unwrap_or(defaults::DEBUG_PORT),
            theme: get(setting_keys::THEME, defaults::THEME),
            close_chrome_after_run: get(setting_keys::CLOSE_CHROME_AFTER_RUN, "true") == "true",
            minimize_to_tray: get(setting_keys::MINIMIZE_TO_TRAY, "true") == "true",
            ai_provider,
            ai_api_key,
            ai_base_url,
            ai_model,
            ai_profiles,
            ai_fallback_enabled,
            ai_prompts,
            telegram,
        })
    }

    pub fn save_settings(&self, s: &AppSettings) -> Result<()> {
        let mut conn = self.lock_conn()?;
        let primary = s
            .ai_profiles
            .iter()
            .find(|p| p.enabled)
            .or_else(|| s.ai_profiles.first());

        let (ai_provider, ai_api_key, ai_base_url, ai_model) = match primary {
            Some(p) => (
                p.provider.clone(),
                p.api_key.clone(),
                p.base_url.clone(),
                p.model.clone(),
            ),
            None => (
                s.ai_provider.clone(),
                s.ai_api_key.clone(),
                s.ai_base_url.clone(),
                s.ai_model.clone(),
            ),
        };
        let mut encrypted_profiles = s.ai_profiles.clone();
        for p in &mut encrypted_profiles {
            p.api_key = encrypt_secret(&p.api_key);
        }
        let ai_api_key_encrypted = encrypt_secret(&ai_api_key);
        let telegram_bot_token_encrypted = encrypt_secret(s.telegram.bot_token.trim());
        let telegram_target_type =
            normalize_telegram_target_type(&s.telegram.target_type, &s.telegram.topic_id);
        let ai_profiles_json = serde_json::to_string(&encrypted_profiles)?;
        let ai_prompts_json = serde_json::to_string(&s.ai_prompts)?;

        let pairs = [
            (setting_keys::CHROME_PROFILE_DIR, s.chrome_profile_dir.clone()),
            (setting_keys::CHROME_EXE_OVERRIDE, s.chrome_exe_override.clone()),
            (setting_keys::DEBUG_PORT, s.debug_port.to_string()),
            (setting_keys::THEME, s.theme.clone()),
            (
                setting_keys::CLOSE_CHROME_AFTER_RUN,
                bool_to_str(s.close_chrome_after_run),
            ),
            (
                setting_keys::MINIMIZE_TO_TRAY,
                bool_to_str(s.minimize_to_tray),
            ),
            (setting_keys::AI_PROVIDER, ai_provider),
            (setting_keys::AI_API_KEY, ai_api_key_encrypted),
            (setting_keys::AI_BASE_URL, ai_base_url),
            (setting_keys::AI_MODEL, ai_model),
            (setting_keys::AI_PROFILES, ai_profiles_json),
            (
                setting_keys::AI_FALLBACK_ENABLED,
                bool_to_str(s.ai_fallback_enabled),
            ),
            (setting_keys::AI_PROMPTS, ai_prompts_json),
            (
                setting_keys::TELEGRAM_ENABLED,
                bool_to_str(s.telegram.enabled),
            ),
            (
                setting_keys::TELEGRAM_BOT_TOKEN,
                telegram_bot_token_encrypted,
            ),
            (
                setting_keys::TELEGRAM_TARGET_TYPE,
                telegram_target_type,
            ),
            (
                setting_keys::TELEGRAM_CHAT_ID,
                s.telegram.chat_id.trim().to_string(),
            ),
            (
                setting_keys::TELEGRAM_TOPIC_ID,
                s.telegram.topic_id.trim().to_string(),
            ),
            (
                setting_keys::TELEGRAM_REPLY_TO_MESSAGE_ID,
                s.telegram.reply_to_message_id.trim().to_string(),
            ),
            (
                setting_keys::TELEGRAM_NOTIFY_TASK_COMPLETE,
                bool_to_str(s.telegram.notify_on_task_complete),
            ),
            (
                setting_keys::TELEGRAM_NOTIFY_TASK_ERROR,
                bool_to_str(s.telegram.notify_on_task_error),
            ),
        ];

        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            )?;
            for (k, v) in pairs {
                stmt.execute(params![k, v])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

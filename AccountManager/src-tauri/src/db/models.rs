use serde::{Deserialize, Serialize};

use crate::ai::{AiProfile, AiPromptConfig};
use crate::constants::{author_filter, defaults, telegram_target_type};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub shortcut_name: String,
    pub profile_dir: String,
    pub theme_color: String,
    pub avatar_index: i32,
    pub fb_name: String,
    #[serde(default)]
    pub fb_uid: String,
    pub note: String,
    pub enabled: bool,
    pub last_run_at: Option<String>,
    pub replies_today: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub match_mode: String, // "ai" | "keyword" | "hybrid"
    pub ai_prompt: String,
    pub ai_generate_reply: bool,
    pub must_keywords: String,
    pub any_keywords: String,
    pub exclude_keywords: String,
    pub regex_pattern: String,
    pub ignore_accents: bool,
    pub reply_templates: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleUpsert {
    pub id: Option<i64>,
    pub name: String,
    pub description: String,
    pub match_mode: String,
    pub ai_prompt: String,
    pub ai_generate_reply: bool,
    pub must_keywords: String,
    pub any_keywords: String,
    pub exclude_keywords: String,
    pub regex_pattern: String,
    pub ignore_accents: bool,
    pub reply_templates: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: i64,
    pub name: String,
    pub account_id: i64,
    pub account_name: String,
    pub account_color: String,
    pub target_url: String,
    pub rule_id: i64,
    pub rule_name: String,
    pub schedule_time: String,
    pub schedule_enabled: bool,
    pub mode: String, // "dry_run" | "manual_approve" | "auto_reply"
    pub max_posts: i32,
    pub time_window_minutes: i32,
    pub max_replies_per_day: i32,
    pub delay_min_sec: i32,
    pub delay_max_sec: i32,
    pub reply_delay_min_sec: i32,
    pub reply_delay_max_sec: i32,
    pub close_tab_after_run: bool,
    pub like_before_comment: bool,
    pub author_filter_mode: String, // "all" | "include" | "exclude"
    pub author_filter_names: Vec<String>,
    pub last_run_at: Option<String>,
    pub last_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskUpsert {
    pub id: Option<i64>,
    pub name: String,
    pub account_id: i64,
    pub target_url: String,
    pub rule_id: i64,
    pub schedule_time: String,
    pub schedule_enabled: bool,
    pub mode: String,
    pub max_posts: i32,
    #[serde(default)]
    pub time_window_minutes: i32,
    pub max_replies_per_day: i32,
    pub delay_min_sec: i32,
    pub delay_max_sec: i32,
    #[serde(default = "default_reply_delay_min_sec")]
    pub reply_delay_min_sec: i32,
    #[serde(default = "default_reply_delay_max_sec")]
    pub reply_delay_max_sec: i32,
    pub close_tab_after_run: bool,
    #[serde(default = "default_fallback_true")]
    pub like_before_comment: bool,
    #[serde(default = "default_author_filter_mode")]
    pub author_filter_mode: String,
    #[serde(default)]
    pub author_filter_names: Vec<String>,
}

fn default_reply_delay_min_sec() -> i32 {
    defaults::TASK_REPLY_DELAY_MIN_SEC
}

fn default_reply_delay_max_sec() -> i32 {
    defaults::TASK_REPLY_DELAY_MAX_SEC
}

fn default_author_filter_mode() -> String {
    author_filter::ALL.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorSuggestion {
    pub name: String,
    pub source: String, // "saved" | "scraped" | "both"
    pub post_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrapedPost {
    pub id: i64,
    pub task_id: i64,
    pub task_name: String,
    pub task_target_url: String,
    pub source_title: String,
    pub account_id: i64,
    pub account_name: String,
    pub account_color: String,
    pub task_rule_id: i64,
    pub task_rule_name: String,
    pub post_hash: String,
    pub post_url: String,
    pub post_time: String,
    pub author: String,
    pub content: String,
    pub matched_rule_id: Option<i64>,
    pub matched_rule_name: String,
    pub match_reason: String,
    pub status: String, // "new" | "ignored" | "pending_approval" | "replied" | "failed"
    pub reply_text: String,
    pub error_message: String,
    pub scan_batch_id: String,
    pub created_at: String,
    pub replied_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub bot_token: String,
    #[serde(default = "default_telegram_target_type")]
    pub target_type: String,
    #[serde(default)]
    pub chat_id: String,
    #[serde(default)]
    pub topic_id: String,
    #[serde(default)]
    pub reply_to_message_id: String,
    #[serde(default = "default_fallback_true")]
    pub notify_on_task_complete: bool,
    #[serde(default = "default_fallback_true")]
    pub notify_on_task_error: bool,
}

fn default_telegram_target_type() -> String {
    telegram_target_type::CHAT.to_string()
}

impl Default for TelegramConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bot_token: String::new(),
            target_type: default_telegram_target_type(),
            chat_id: String::new(),
            topic_id: String::new(),
            reply_to_message_id: String::new(),
            notify_on_task_complete: true,
            notify_on_task_error: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub chrome_profile_dir: String,
    pub chrome_exe_override: String,
    pub debug_port: u16,
    pub theme: String, // "system" | "light" | "dark"
    pub close_chrome_after_run: bool,
    #[serde(default = "default_fallback_true")]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub ai_provider: String,
    #[serde(default)]
    pub ai_api_key: String,
    #[serde(default)]
    pub ai_base_url: String,
    #[serde(default)]
    pub ai_model: String,
    #[serde(default)]
    pub ai_profiles: Vec<AiProfile>,
    #[serde(default = "default_fallback_true")]
    pub ai_fallback_enabled: bool,
    #[serde(default)]
    pub ai_prompts: AiPromptConfig,
    #[serde(default)]
    pub telegram: TelegramConfig,
}

fn default_fallback_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityLog {
    pub id: i64,
    pub timestamp: String,
    pub level: String,
    pub task_id: Option<i64>,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStat {
    pub date_key: String,
    pub label: String,
    pub scanned: i64,
    pub matched: i64,
    pub replied: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountStat {
    pub account_id: i64,
    pub name: String,
    pub color: String,
    pub enabled: bool,
    pub scanned: i64,
    pub matched: i64,
    pub replied: i64,
    pub pending: i64,
    pub failed: i64,
    pub replies_today: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStat {
    pub key: String,
    pub label: String,
    pub task_name: String,
    pub scanned: i64,
    pub evaluated: i64,
    pub matched: i64,
    pub match_rate: i64,
    pub replied: i64,
    pub pending: i64,
    pub failed: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub total_scanned: i64,
    pub scanned_today: i64,
    pub evaluated: i64,
    pub matched: i64,
    pub match_rate: i64,
    pub replied: i64,
    pub replied_today: i64,
    pub pending: i64,
    pub failed: i64,
    pub new_posts: i64,
    pub total_pending_all: i64,
    pub daily: Vec<DailyStat>,
    pub by_account: Vec<AccountStat>,
    pub by_group: Vec<GroupStat>,
}

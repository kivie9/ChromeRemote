//! Tập trung toàn bộ hằng số domain, cấu hình mặc định, tên sự kiện Tauri,
//! khóa settings, đường dẫn và tham số timing của ứng dụng.

pub mod post_status {
    pub const NEW: &str = "new";
    pub const PENDING_APPROVAL: &str = "pending_approval";
    pub const REPLIED: &str = "replied";
    pub const FAILED: &str = "failed";
    pub const IGNORED: &str = "ignored";
    pub const ALL: &str = "all";
}

pub mod match_mode {
    pub const AI: &str = "ai";
    pub const KEYWORD: &str = "keyword";
    pub const HYBRID: &str = "hybrid";
}

pub mod task_mode {
    pub const MANUAL_APPROVE: &str = "manual_approve";
    pub const AUTO_REPLY: &str = "auto_reply";
}

pub mod telegram_target_type {
    pub const CHAT: &str = "chat";
    pub const TOPIC: &str = "topic";
    pub const CHANNEL_COMMENT: &str = "channel_comment";
}

pub mod author_filter {
    pub const ALL: &str = "all";
    pub const INCLUDE: &str = "include";
    pub const EXCLUDE: &str = "exclude";

    pub const SOURCE_BOTH: &str = "both";
    pub const SOURCE_SAVED: &str = "saved";
    pub const SOURCE_SCRAPED: &str = "scraped";
}

pub mod log_level {
    pub const INFO: &str = "info";
    pub const SUCCESS: &str = "success";
    pub const WARN: &str = "warn";
    pub const ERROR: &str = "error";
}

pub mod events {
    pub const TASK_LOG: &str = "task-log";
    pub const RUNNER_STATUS: &str = "runner-status";
    pub const DATA_UPDATED: &str = "data-updated";
}

pub mod setting_keys {
    pub const CHROME_PROFILE_DIR: &str = "chrome_profile_dir";
    pub const CHROME_EXE_OVERRIDE: &str = "chrome_exe_override";
    pub const DEBUG_PORT: &str = "debug_port";
    pub const THEME: &str = "theme";
    pub const CLOSE_CHROME_AFTER_RUN: &str = "close_chrome_after_run";
    pub const MINIMIZE_TO_TRAY: &str = "minimize_to_tray";
    pub const AI_PROVIDER: &str = "ai_provider";
    pub const AI_API_KEY: &str = "ai_api_key";
    pub const AI_BASE_URL: &str = "ai_base_url";
    pub const AI_MODEL: &str = "ai_model";
    pub const AI_PROFILES: &str = "ai_profiles";
    pub const AI_FALLBACK_ENABLED: &str = "ai_fallback_enabled";
    pub const AI_PROMPTS: &str = "ai_prompts";
    pub const TELEGRAM_ENABLED: &str = "telegram_enabled";
    pub const TELEGRAM_BOT_TOKEN: &str = "telegram_bot_token";
    pub const TELEGRAM_TARGET_TYPE: &str = "telegram_target_type";
    pub const TELEGRAM_CHAT_ID: &str = "telegram_chat_id";
    pub const TELEGRAM_TOPIC_ID: &str = "telegram_topic_id";
    pub const TELEGRAM_REPLY_TO_MESSAGE_ID: &str = "telegram_reply_to_message_id";
    pub const TELEGRAM_NOTIFY_TASK_COMPLETE: &str = "telegram_notify_task_complete";
    pub const TELEGRAM_NOTIFY_TASK_ERROR: &str = "telegram_notify_task_error";
}

pub mod ai_providers {
    pub const GEMINI: &str = "gemini";
    pub const OPENAI_COMPATIBLE: &str = "openai_compatible";
    pub const ANTHROPIC: &str = "anthropic";

    pub const CLI_GEMINI: &str = "cli_gemini";
    pub const CLI_CODEX: &str = "cli_codex";
    pub const CLI_CLAUDE: &str = "cli_claude";
    pub const CLI_OPENCODE: &str = "cli_opencode";
    pub const CLI_COPILOT: &str = "cli_copilot";
    pub const CLI_QWEN: &str = "cli_qwen";
    pub const CLI_AGY: &str = "cli_agy";
    pub const CLI_CUSTOM: &str = "cli_custom";
}

pub mod urls {
    pub const FACEBOOK_HOME: &str = "https://www.facebook.com";
    pub const FACEBOOK_DOMAIN: &str = "facebook.com";

    pub const GEMINI_API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta";
    pub const ANTHROPIC_API_BASE: &str = "https://api.anthropic.com/v1";
    pub const OPENAI_API_BASE: &str = "https://api.openai.com/v1";

    pub const OPENROUTER_REFERER: &str = "https://github.com/ChromeMCP/AccountManager";
    pub const OPENROUTER_TITLE: &str = "AccountManager";
    pub const TELEGRAM_API_BASE: &str = "https://api.telegram.org";
}

pub mod paths {
    pub const APP_DIR: &str = "AccountManager";
    pub const DATA_DIR: &str = "data";
    pub const DB_FILE: &str = "app.db";
    pub const CHROME_PROFILE_DIR: &str = "ChromeProfile";
    pub const PROFILE_DATA_DIR: &str = "ProfileData";
    pub const PROFILES_CSV: &str = "profiles.csv";
    pub const CHROME_PATH_FILE: &str = "chrome-path.txt";
    pub const PORTABLE_CHROME_DIR: &str = "chrome";
    pub const CHROME_EXE: &str = "chrome.exe";
    pub const DEVTOOLS_ACTIVE_PORT_FILE: &str = "DevToolsActivePort";
}

pub mod security {
    pub const SECRET_DPAPI_PREFIX: &str = "dpapi:v1:";
}

pub mod date_range {
    pub const ALL: &str = "all";
    pub const TODAY: &str = "today";
    pub const YESTERDAY: &str = "yesterday";
    pub const LAST_7D: &str = "7d";
    pub const LAST_30D: &str = "30d";
}

pub mod defaults {
    pub const DEBUG_PORT: u16 = 9225;
    pub const THEME: &str = "system";
    pub const ACCOUNT_THEME_COLOR: &str = "#1E88E5";
    pub const ACCOUNT_AVATAR_BASE_INDEX: i32 = 27;
    pub const ACCOUNT_AVATAR_MODULO: i32 = 29;

    pub const AI_MODEL: &str = "gemini-2.5-flash";
    pub const AI_PROFILE_DEFAULT_ID: &str = "default-1";
    pub const AI_HTTP_TIMEOUT_SEC: u64 = 60;
    pub const AI_CLI_TIMEOUT_SEC: u64 = 90;
    pub const AI_MODELS_FETCH_TIMEOUT_SEC: u64 = 25;
    pub const AI_TIMEOUT_MIN_SEC: u64 = 10;
    pub const AI_TIMEOUT_MAX_SEC: u64 = 300;
    pub const AI_MODELS_FETCH_MAX_SEC: u64 = 60;
    pub const AI_TEMPERATURE: f64 = 0.2;
    pub const AI_MAX_TOKENS: u32 = 1024;
    pub const ANTHROPIC_VERSION: &str = "2023-06-01";

    pub const POSTS_LIST_LIMIT: i64 = 200;
    pub const POSTS_BATCH_EVAL_LIMIT: i64 = 500;
    pub const AUTHOR_SUGGESTIONS_LIMIT: i64 = 500;
    pub const ACTIVITY_LOGS_LIST_LIMIT: i64 = 500;
    pub const ACTIVITY_LOGS_MAX_RETENTION: i64 = 5000;

    pub const DB_BUSY_TIMEOUT_MS: u64 = 5000;
    pub const WORKSPACE_SEARCH_MAX_DEPTH: usize = 6;
    pub const SPINTAX_MAX_PASSES: usize = 5;

    pub const TASK_REPLY_DELAY_MIN_SEC: i32 = 25;
    pub const TASK_REPLY_DELAY_MAX_SEC: i32 = 60;
    pub const AI_REPLY_MAX_CHARS: usize = 450;
    pub const DASHBOARD_DAILY_CHART_DAYS: i64 = 7;

    pub const TELEGRAM_HTTP_TIMEOUT_SEC: u64 = 15;
    pub const TELEGRAM_MAX_MESSAGE_CHARS: usize = 4096;
}

pub mod schedule {
    pub const PREFIX_EVERY: &str = "every:";
    pub const PREFIX_CRON: &str = "cron:";
    pub const DAYS_SEPARATOR: char = '#';
    pub const INTERVAL_MIN_MINUTES: u32 = 5;
    pub const INTERVAL_MAX_MINUTES: u32 = 720;
    pub const MINUTES_PER_DAY: u32 = 1440;
    pub const CRON_FIELD_COUNT: usize = 5;
}

pub mod timings {
    pub const SCHEDULER_POLL_INTERVAL_SECS: u64 = 20;
    pub const SCHEDULER_CATCHUP_MAX_MINS: i64 = 60;
    pub const SCHEDULER_CATCHUP_LABEL_MIN_MINS: i64 = 2;

    pub const CDP_HTTP_TIMEOUT_SECS: u64 = 2;
    pub const CDP_CMD_TIMEOUT_SECS: u64 = 25;
    pub const CDP_STARTUP_POLL_ATTEMPTS: usize = 30;
    pub const CDP_NEW_WINDOW_POLL_ATTEMPTS: usize = 20;
    pub const CDP_STARTUP_FALLBACK_ATTEMPT: usize = 6;
    pub const CDP_POLL_INTERVAL_MS: u64 = 500;
    pub const CDP_LOAD_POLL_ATTEMPTS: usize = 30;
    pub const CDP_POST_LOAD_SETTLE_SECS: u64 = 2;
    pub const CDP_HOVER_PRE_OFFSET_PX: f64 = 40.0;
    pub const CDP_HOVER_MIN_X_PX: f64 = 10.0;
    pub const CDP_HOVER_SETTLE_MS: u64 = 40;
    pub const CDP_CLOSE_DELAY_MS: u64 = 300;
    pub const CDP_WINDOW_SIZE: &str = "1280,900";
    pub const CDP_KEY_ENTER: u32 = 13;

    pub const SCANNER_FEED_WAIT_ATTEMPTS: usize = 10;
    pub const SCANNER_FEED_WAIT_MS: u64 = 1000;
    pub const SCANNER_MAX_EMPTY_SCROLLS: usize = 4;
    pub const SCANNER_MAX_ROUNDS: usize = 60;
    pub const SCANNER_EXPAND_PASSES: usize = 2;
    pub const SCANNER_EXPAND_CLICK_WAIT_MS: u64 = 800;
    pub const SCANNER_EXPAND_RETRY_WAIT_MS: u64 = 500;
    pub const SCANNER_MAX_HOVER_PER_ROUND: usize = 12;
    pub const SCANNER_HOVER_WAIT_MS: u64 = 180;
    pub const SCANNER_HOVER_CLEAR_MS: u64 = 80;
    pub const SCANNER_HOVER_SCROLL_MS: u64 = 60;
    pub const SCANNER_MIN_CONTENT_LEN: usize = 8;
    pub const SCANNER_EARLY_STOP_ROUNDS: usize = 3;
    pub const SCANNER_SCROLL_MIN_PX: i32 = 360;
    pub const SCANNER_SCROLL_MAX_PX: i32 = 480;
    pub const SCANNER_SNIPPET_CHARS: usize = 55;

    pub const RESPONDER_FOCUS_MAX_ATTEMPTS: usize = 12;
    pub const RESPONDER_FOCUS_POLL_MS: u64 = 500;
    pub const RESPONDER_LIKE_WAIT_MS: u64 = 900;
    pub const RESPONDER_FOCUS_WAIT_MS: u64 = 800;
    pub const RESPONDER_TYPE_WAIT_MS: u64 = 900;
    pub const RESPONDER_CONFIRM_POLL_MS: u64 = 500;
    pub const RESPONDER_CONFIRM_MAX_ATTEMPTS: usize = 40;
    pub const RESPONDER_CONFIRM_STABLE_STREAK: usize = 2;
    pub const RESPONDER_CONFIRM_BOX_ONLY_STREAK: usize = 4;
    pub const RESPONDER_FALLBACK_SUBMIT_ATTEMPT: usize = 8;
    pub const RESPONDER_POST_CONFIRM_SETTLE_SECS: u64 = 5;
    pub const RESPONDER_SNIPPET_CHECK_CHARS: usize = 28;
    pub const RESPONDER_EXISTING_CHECK_MIN_CHARS: usize = 8;
}

export type NavKey =
  | "dashboard"
  | "accounts"
  | "tasks"
  | "rules"
  | "posts"
  | "ai"
  | "logs"
  | "settings";
export type AiConfigTab = "providers" | "prompts";
export type LogDrawerMode = "collapsed" | "normal" | "expanded";
export type LogLevel = "info" | "success" | "warn" | "error";
export type LogLevelFilter = "all" | LogLevel;

export interface Account {
  id: number;
  shortcut_name: string;
  profile_dir: string;
  theme_color: string;
  avatar_index: number;
  fb_name: string;
  fb_uid: string;
  note: string;
  enabled: boolean;
  last_run_at: string | null;
  replies_today: number;
}

export type MatchMode = "ai" | "keyword" | "hybrid";

export interface Rule {
  id: number;
  name: string;
  description: string;
  match_mode: MatchMode;
  ai_prompt: string;
  ai_generate_reply: boolean;
  must_keywords: string;
  any_keywords: string;
  exclude_keywords: string;
  regex_pattern: string;
  ignore_accents: boolean;
  reply_templates: string[];
  created_at: string;
}

export type RuleUpsert = Omit<Rule, "id" | "created_at"> & {
  id: number | null;
};

export interface MatchOutcome {
  matched: boolean;
  reason: string;
  matched_keywords: string[];
  sample_reply: string | null;
}

export type TaskMode = "dry_run" | "manual_approve" | "auto_reply";
export type AuthorFilterMode = "all" | "include" | "exclude";
export type ScheduleMode = "interval" | "fixed";
export type TaskFormTab = "source" | "schedule" | "behavior";
export type TasksPageTab = "list" | "queue";
export type ScheduleWarningSeverity = "warn" | "danger";
export type ScheduleWarningCode =
  | "overlap"
  | "high_frequency"
  | "night_hours"
  | "unlimited_auto_reply";

export interface ScheduleWarning {
  code: ScheduleWarningCode;
  severity: ScheduleWarningSeverity;
  title: string;
  detail: string;
}

export interface AuthorSuggestion {
  name: string;
  source: "saved" | "scraped" | "both";
  post_count: number;
}

export interface Task {
  id: number;
  name: string;
  account_id: number;
  account_name: string;
  account_color: string;
  target_url: string;
  rule_id: number;
  rule_name: string;
  schedule_time: string;
  schedule_enabled: boolean;
  mode: TaskMode;
  max_posts: number;
  time_window_minutes: number;
  max_replies_per_day: number;
  delay_min_sec: number;
  delay_max_sec: number;
  reply_delay_min_sec: number;
  reply_delay_max_sec: number;
  close_tab_after_run: boolean;
  like_before_comment: boolean;
  author_filter_mode: AuthorFilterMode;
  author_filter_names: string[];
  last_run_at: string | null;
  last_status: string;
}

export type TaskUpsert = Omit<
  Task,
  "id" | "account_name" | "account_color" | "rule_name" | "last_run_at" | "last_status"
> & {
  id: number | null;
};

export type PostStatus = "new" | "ignored" | "pending_approval" | "replied" | "failed";
export type PostFilter = "all" | PostStatus;
export type PostGroupBy = "none" | "batch" | "task" | "rule";
export type PostDateRange = "all" | "today" | "yesterday" | "7d" | "30d";
export type PostViewMode = "grid" | "list";

export interface ScrapedPost {
  id: number;
  task_id: number;
  task_name: string;
  task_target_url: string;
  source_title: string;
  account_id: number;
  account_name: string;
  account_color: string;
  task_rule_id: number;
  task_rule_name: string;
  post_hash: string;
  post_url: string;
  post_time: string;
  author: string;
  content: string;
  matched_rule_id: number | null;
  matched_rule_name: string;
  match_reason: string;
  status: PostStatus;
  reply_text: string;
  error_message: string;
  scan_batch_id: string;
  created_at: string;
  replied_at: string | null;
}

export interface BatchEvalResult {
  evaluated: number;
  matched: number;
  ignored: number;
  errors: number;
}

export interface BatchReplyResult {
  total: number;
  sent: number;
  failed: number;
}

export type AiProvider =
  | "gemini"
  | "openai_compatible"
  | "anthropic"
  | "cli_gemini"
  | "cli_codex"
  | "cli_claude"
  | "cli_opencode"
  | "cli_copilot"
  | "cli_qwen"
  | "cli_agy"
  | "cli_custom";

export interface AiProfile {
  id: string;
  name: string;
  enabled: boolean;
  provider: AiProvider;
  api_key: string;
  base_url: string;
  model: string;
  cli_command: string;
  cli_args: string;
  timeout_sec: number;
}

export interface DetectedCli {
  id: string;
  command: string;
  available: boolean;
  path: string;
}

export interface AiPromptConfig {
  eval_system_prompt: string;
  eval_user_prompt_template: string;
  reply_guide_prompt: string;
  no_reply_guide_prompt: string;
  test_system_prompt: string;
  test_user_prompt: string;
}

export type ThemeMode = "system" | "light" | "dark";
export type TelegramTargetType = "chat" | "topic" | "channel_comment";

export interface TelegramConfig {
  enabled: boolean;
  bot_token: string;
  target_type: TelegramTargetType;
  chat_id: string;
  topic_id: string;
  reply_to_message_id: string;
  notify_on_task_complete: boolean;
  notify_on_task_error: boolean;
}

export interface TelegramDetectedChat {
  target_type: TelegramTargetType;
  chat_id: string;
  topic_id: string;
  reply_to_message_id: string;
  label: string;
}

export interface AppSettings {
  chrome_profile_dir: string;
  chrome_exe_override: string;
  debug_port: number;
  theme: ThemeMode;
  close_chrome_after_run: boolean;
  minimize_to_tray: boolean;
  /** @deprecated Kept for backwards compatibility with backend settings; use `ai_profiles`. */
  ai_provider: AiProvider;
  /** @deprecated Kept for backwards compatibility with backend settings; use `ai_profiles`. */
  ai_api_key: string;
  /** @deprecated Kept for backwards compatibility with backend settings; use `ai_profiles`. */
  ai_base_url: string;
  /** @deprecated Kept for backwards compatibility with backend settings; use `ai_profiles`. */
  ai_model: string;
  ai_profiles: AiProfile[];
  ai_fallback_enabled: boolean;
  ai_prompts: AiPromptConfig;
  telegram: TelegramConfig;
}

export interface ResolvedChrome {
  path: string;
  source: string;
}

export interface LogEvent {
  id?: number;
  timestamp: string;
  level: LogLevel;
  task_id: number | null;
  message: string;
  created_at?: string;
}

export interface IndexedLog extends LogEvent {
  id: number;
}

export interface RunnerStatus {
  is_running: boolean;
  active_task_id: number | null;
  active_task_name: string | null;
  queued_task_ids: number[];
}

export interface UpcomingTaskRun {
  task: Task;
  runAt: Date;
  gapFromPrevSameAccountMins: number | null;
  isCloseToPrevSameAccount: boolean;
}

export interface DailyStat {
  date_key: string;
  label: string;
  scanned: number;
  matched: number;
  replied: number;
}

export interface AccountStat {
  account_id: number;
  name: string;
  color: string;
  enabled: boolean;
  scanned: number;
  matched: number;
  replied: number;
  pending: number;
  failed: number;
  replies_today: number;
}

export interface GroupStat {
  key: string;
  label: string;
  task_name: string;
  scanned: number;
  evaluated: number;
  matched: number;
  match_rate: number;
  replied: number;
  pending: number;
  failed: number;
}

export interface DashboardSummary {
  total_scanned: number;
  scanned_today: number;
  evaluated: number;
  matched: number;
  match_rate: number;
  replied: number;
  replied_today: number;
  pending: number;
  failed: number;
  new_posts: number;
  total_pending_all: number;
  daily: DailyStat[];
  by_account: AccountStat[];
  by_group: GroupStat[];
}

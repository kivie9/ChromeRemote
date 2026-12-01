import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { POSTS_PAGE_SIZE, TAURI_EVENTS } from "../constants/defaults";
import type {
  Account,
  AiProfile,
  AppSettings,
  AuthorSuggestion,
  BatchEvalResult,
  BatchReplyResult,
  DashboardSummary,
  DetectedCli,
  LogEvent,
  MatchOutcome,
  PostDateRange,
  PostFilter,
  ResolvedChrome,
  Rule,
  RuleUpsert,
  RunnerStatus,
  ScrapedPost,
  Task,
  TaskUpsert,
  TelegramConfig,
  TelegramDetectedChat,
} from "../types";

export const api = {
  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) => invoke<void>("save_settings", { settings }),
  testTelegramConnection: (config: TelegramConfig) =>
    invoke<string>("test_telegram_connection", { config }),
  detectTelegramChatId: (botToken: string) =>
    invoke<TelegramDetectedChat>("detect_telegram_chat_id", { botToken }),
  detectChrome: () => invoke<ResolvedChrome | null>("detect_chrome"),
  pickDirectory: (initialDir?: string, title?: string) =>
    invoke<string | null>("pick_directory", {
      initialDir: initialDir ?? null,
      title: title ?? null,
    }),

  syncProfilesFromCsv: () => invoke<number>("sync_profiles_from_csv"),
  listAccounts: () => invoke<Account[]>("list_accounts"),
  updateAccountMeta: (id: number, fbName: string, note: string, enabled: boolean) =>
    invoke<void>("update_account_meta", { id, fbName, note, enabled }),
  resetAccountFbUid: (id: number) => invoke<void>("reset_account_fb_uid", { id }),
  openAccountChrome: (accountId: number, url?: string) =>
    invoke<void>("open_account_chrome", { accountId, url: url ?? null }),

  listRules: () => invoke<Rule[]>("list_rules"),
  upsertRule: (input: RuleUpsert) => invoke<number>("upsert_rule", { input }),
  deleteRule: (id: number) => invoke<void>("delete_rule", { id }),
  testRuleMatch: (content: string, ruleId: number) =>
    invoke<MatchOutcome>("test_rule_match", { content, ruleId, rule: null }),
  testAiConnection: (profile: AiProfile) =>
    invoke<string>("test_ai_connection", { profile }),
  fetchAiModels: (profile: AiProfile) =>
    invoke<string[]>("fetch_ai_models", { profile }),
  detectAiClis: () => invoke<DetectedCli[]>("detect_ai_clis"),

  listTasks: () => invoke<Task[]>("list_tasks"),
  upsertTask: (input: TaskUpsert) => invoke<number>("upsert_task", { input }),
  deleteTask: (id: number) => invoke<void>("delete_task", { id }),
  runTaskNow: (taskId: number) => invoke<void>("run_task_now", { taskId }),
  removeQueuedTask: (taskId: number) => invoke<boolean>("remove_queued_task", { taskId }),
  clearTaskQueue: () => invoke<number>("clear_task_queue"),
  stopRunningTask: () => invoke<void>("stop_running_task"),
  getRunnerStatus: () => invoke<RunnerStatus>("get_runner_status"),
  listAuthorSuggestions: () => invoke<AuthorSuggestion[]>("list_author_suggestions"),
  deleteSavedAuthor: (name: string) => invoke<void>("delete_saved_author", { name }),

  listPosts: (statusFilter?: PostFilter, limit = POSTS_PAGE_SIZE) =>
    invoke<ScrapedPost[]>("list_posts", {
      statusFilter: statusFilter && statusFilter !== "all" ? statusFilter : null,
      limit,
    }),
  getDashboardStats: (dateRange: PostDateRange) =>
    invoke<DashboardSummary>("get_dashboard_stats", { dateRange }),
  clearPosts: () => invoke<void>("clear_posts"),
  deletePost: (postId: number) => invoke<void>("delete_post", { postId }),
  deletePosts: (postIds: number[]) => invoke<number>("delete_posts", { postIds }),
  approvePostReply: (postId: number, replyText: string, allowReplied = false) =>
    invoke<void>("approve_post_reply", { postId, replyText, allowReplied }),
  dismissPost: (postId: number) => invoke<void>("dismiss_post", { postId }),
  evaluateNewPosts: (ruleId?: number | null, postIds?: number[] | null) =>
    invoke<BatchEvalResult>("evaluate_new_posts", {
      ruleId: ruleId ?? null,
      postIds: postIds ?? null,
    }),
  evaluateSinglePost: (postId: number, ruleId?: number | null) =>
    invoke<MatchOutcome>("evaluate_single_post", { postId, ruleId: ruleId ?? null }),
  replyTaskPosts: (
    taskId: number,
    postIds?: number[] | null,
    includeReplied = false
  ) =>
    invoke<BatchReplyResult>("reply_task_posts", {
      taskId,
      postIds: postIds ?? null,
      includeReplied,
    }),
  listActivityLogs: (limit?: number) =>
    invoke<LogEvent[]>("list_activity_logs", { limit: limit ?? null }),
  clearActivityLogs: () => invoke<void>("clear_activity_logs"),

  onTaskLog: (cb: (ev: LogEvent) => void): Promise<UnlistenFn> =>
    listen<LogEvent>(TAURI_EVENTS.TASK_LOG, (e) => cb(e.payload)),
  onRunnerStatus: (cb: (st: RunnerStatus) => void): Promise<UnlistenFn> =>
    listen<RunnerStatus>(TAURI_EVENTS.RUNNER_STATUS, (e) => cb(e.payload)),
  onDataUpdated: (cb: () => void): Promise<UnlistenFn> =>
    listen(TAURI_EVENTS.DATA_UPDATED, () => cb()),
};

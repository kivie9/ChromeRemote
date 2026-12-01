import type {
  AiConfigTab,
  AuthorFilterMode,
  LogDrawerMode,
  LogLevelFilter,
  MatchMode,
  PostDateRange,
  PostFilter,
  PostGroupBy,
  PostStatus,
  PostViewMode,
  ScheduleMode,
  TaskFormTab,
  TaskMode,
  TasksPageTab,
  TelegramTargetType,
  ThemeMode,
} from "../types";

export const POST_STATUS = {
  NEW: "new",
  PENDING_APPROVAL: "pending_approval",
  REPLIED: "replied",
  FAILED: "failed",
  IGNORED: "ignored",
} as const satisfies Record<string, PostStatus>;

export const MATCH_MODE = {
  AI: "ai",
  HYBRID: "hybrid",
  KEYWORD: "keyword",
} as const satisfies Record<string, MatchMode>;

export const TASK_MODE = {
  MANUAL_APPROVE: "manual_approve",
  AUTO_REPLY: "auto_reply",
} as const satisfies Record<string, TaskMode>;

export const TASK_MODE_OPTIONS: ReadonlyArray<{
  key: TaskMode;
  label: string;
  description: string;
}> = [
  {
    key: TASK_MODE.MANUAL_APPROVE,
    label: "Chờ duyệt tay",
    description: "Lưu bài AI khớp vào Chờ duyệt để bạn kiểm tra trước khi gửi",
  },
  {
    key: TASK_MODE.AUTO_REPLY,
    label: "Tự động trả lời",
    description: "Quét xong & AI chấm khớp sẽ tự gửi bình luận luôn",
  },
];

export const TASK_FORM_TAB = {
  SOURCE: "source",
  SCHEDULE: "schedule",
  BEHAVIOR: "behavior",
} as const satisfies Record<string, TaskFormTab>;

export const TASK_FORM_TAB_OPTIONS: ReadonlyArray<{ key: TaskFormTab; label: string }> = [
  { key: TASK_FORM_TAB.SOURCE, label: "Nguồn quét & Bộ lọc" },
  { key: TASK_FORM_TAB.SCHEDULE, label: "Lịch chạy" },
  { key: TASK_FORM_TAB.BEHAVIOR, label: "Hành vi & An toàn" },
];

export const SCHEDULE_MODE = {
  INTERVAL: "interval",
  FIXED: "fixed",
} as const satisfies Record<string, ScheduleMode>;

export const SCHEDULE_MODE_OPTIONS: ReadonlyArray<{ key: ScheduleMode; label: string }> = [
  { key: SCHEDULE_MODE.INTERVAL, label: "Lặp định kỳ" },
  { key: SCHEDULE_MODE.FIXED, label: "Mốc giờ cố định" },
];

export const AUTHOR_FILTER_MODE = {
  ALL: "all",
  INCLUDE: "include",
  EXCLUDE: "exclude",
} as const satisfies Record<string, AuthorFilterMode>;

export const POST_GROUP_BY = {
  NONE: "none",
  BATCH: "batch",
  TASK: "task",
  RULE: "rule",
} as const satisfies Record<string, PostGroupBy>;

export const POST_VIEW_MODE = {
  GRID: "grid",
  LIST: "list",
} as const satisfies Record<string, PostViewMode>;

export const POST_DATE_RANGE = {
  ALL: "all",
  TODAY: "today",
  YESTERDAY: "yesterday",
  LAST_7D: "7d",
  LAST_30D: "30d",
} as const satisfies Record<string, PostDateRange>;

export const THEME_MODE = {
  SYSTEM: "system",
  LIGHT: "light",
  DARK: "dark",
} as const satisfies Record<string, ThemeMode>;

export const usesAiMode = (mode: MatchMode): boolean =>
  mode === MATCH_MODE.AI || mode === MATCH_MODE.HYBRID;

export const usesKeywordMode = (mode: MatchMode): boolean =>
  mode === MATCH_MODE.KEYWORD || mode === MATCH_MODE.HYBRID;

export const canReplyPost = (status: PostStatus): boolean =>
  status === POST_STATUS.PENDING_APPROVAL || status === POST_STATUS.FAILED;

export const isPostReadyToReply = (post: {
  status: PostStatus;
  reply_text: string;
  post_url: string;
}): boolean =>
  canReplyPost(post.status) &&
  post.reply_text.trim().length > 0 &&
  post.post_url.trim().length > 0;

export const isPostRepliedReadyToRetry = (post: {
  status: PostStatus;
  reply_text: string;
  post_url: string;
}): boolean =>
  post.status === POST_STATUS.REPLIED &&
  post.reply_text.trim().length > 0 &&
  post.post_url.trim().length > 0;

export const MATCH_MODE_LABELS: Record<MatchMode, { label: string; cls: string }> = {
  ai: { label: "AI đánh giá", cls: "tag-accent" },
  hybrid: { label: "Từ khóa + AI", cls: "tag-warn" },
  keyword: { label: "Chỉ từ khóa", cls: "tag-neutral" },
};

export const MATCH_MODE_SELECT_OPTIONS: ReadonlyArray<{ value: MatchMode; label: string }> = [
  { value: MATCH_MODE.AI, label: "AI đánh giá toàn bộ (Khuyên dùng)" },
  { value: MATCH_MODE.HYBRID, label: "Từ khóa lọc sơ bộ → AI đánh giá lại" },
  { value: MATCH_MODE.KEYWORD, label: "Chỉ dùng Từ khóa / Regex (không tốn AI)" },
];

export const POST_STATUS_MAP: Record<PostStatus, { label: string; cls: string }> = {
  new: { label: "Mới quét", cls: "tag-accent" },
  pending_approval: { label: "AI khớp • Chờ duyệt", cls: "tag-warn" },
  replied: { label: "Đã bình luận", cls: "tag-success" },
  failed: { label: "Lỗi gửi", cls: "tag-danger" },
  ignored: { label: "Không khớp / Bỏ qua", cls: "tag-neutral" },
};

export const POST_FILTER_TABS: ReadonlyArray<{ key: PostFilter; label: string }> = [
  { key: "all", label: "Tất cả" },
  { key: POST_STATUS.NEW, label: "Mới quét" },
  { key: POST_STATUS.PENDING_APPROVAL, label: "Chờ duyệt" },
  { key: POST_STATUS.REPLIED, label: "Đã bình luận" },
  { key: POST_STATUS.FAILED, label: "Lỗi gửi" },
  { key: POST_STATUS.IGNORED, label: "Bỏ qua" },
];

export const POST_GROUP_OPTIONS: ReadonlyArray<{ key: PostGroupBy; label: string }> = [
  { key: POST_GROUP_BY.BATCH, label: "Theo đợt quét" },
  { key: POST_GROUP_BY.TASK, label: "Theo nhiệm vụ" },
  { key: POST_GROUP_BY.RULE, label: "Theo quy tắc" },
  { key: POST_GROUP_BY.NONE, label: "Không gom" },
];

export const POST_DATE_OPTIONS: ReadonlyArray<{ key: PostDateRange; label: string }> = [
  { key: POST_DATE_RANGE.ALL, label: "Mọi thời gian" },
  { key: POST_DATE_RANGE.TODAY, label: "Hôm nay" },
  { key: POST_DATE_RANGE.YESTERDAY, label: "Hôm qua" },
  { key: POST_DATE_RANGE.LAST_7D, label: "7 ngày qua" },
  { key: POST_DATE_RANGE.LAST_30D, label: "30 ngày qua" },
];

export const VALID_POST_GROUP_BYS: ReadonlyArray<PostGroupBy> = [
  POST_GROUP_BY.NONE,
  POST_GROUP_BY.BATCH,
  POST_GROUP_BY.TASK,
  POST_GROUP_BY.RULE,
];

export const AI_CONFIG_TAB = {
  PROVIDERS: "providers",
  PROMPTS: "prompts",
} as const satisfies Record<string, AiConfigTab>;

export const AI_CONFIG_TAB_OPTIONS: ReadonlyArray<{ key: AiConfigTab; label: string }> = [
  { key: AI_CONFIG_TAB.PROVIDERS, label: "Nguồn AI & Ưu tiên" },
  { key: AI_CONFIG_TAB.PROMPTS, label: "Prompt hệ thống (JSON)" },
];

export const VALID_AI_CONFIG_TABS: ReadonlyArray<AiConfigTab> = [
  AI_CONFIG_TAB.PROVIDERS,
  AI_CONFIG_TAB.PROMPTS,
];

export const LOG_DRAWER_MODE = {
  COLLAPSED: "collapsed",
  NORMAL: "normal",
  EXPANDED: "expanded",
} as const satisfies Record<string, LogDrawerMode>;

export const VALID_LOG_DRAWER_MODES: ReadonlyArray<LogDrawerMode> = [
  LOG_DRAWER_MODE.COLLAPSED,
  LOG_DRAWER_MODE.NORMAL,
  LOG_DRAWER_MODE.EXPANDED,
];

export const LOG_LEVEL_FILTER_OPTIONS: ReadonlyArray<{ key: LogLevelFilter; label: string }> = [
  { key: "all", label: "Tất cả" },
  { key: "info", label: "Thông tin" },
  { key: "success", label: "Thành công" },
  { key: "warn", label: "Cảnh báo" },
  { key: "error", label: "Lỗi" },
];

export const VALID_POST_VIEW_MODES: ReadonlyArray<PostViewMode> = [
  POST_VIEW_MODE.GRID,
  POST_VIEW_MODE.LIST,
];

export const TASKS_PAGE_TAB = {
  LIST: "list",
  QUEUE: "queue",
} as const satisfies Record<string, TasksPageTab>;

export const TASKS_PAGE_TAB_OPTIONS: ReadonlyArray<{ key: TasksPageTab; label: string }> = [
  { key: TASKS_PAGE_TAB.LIST, label: "Danh sách nhiệm vụ" },
  { key: TASKS_PAGE_TAB.QUEUE, label: "Đang chạy & Sắp chạy" },
];

export const TELEGRAM_TARGET_TYPE = {
  CHAT: "chat",
  TOPIC: "topic",
  CHANNEL_COMMENT: "channel_comment",
} as const satisfies Record<string, TelegramTargetType>;

export const TELEGRAM_TARGET_TYPE_OPTIONS: ReadonlyArray<{
  value: TelegramTargetType;
  label: string;
  description: string;
}> = [
  {
    value: TELEGRAM_TARGET_TYPE.CHAT,
    label: "Chat cá nhân / Nhóm thường / Kênh (Channel)",
    description: "Gửi thẳng vào cuộc trò chuyện, nhóm không chia Topic hoặc đăng thành bài mới trong Channel.",
  },
  {
    value: TELEGRAM_TARGET_TYPE.TOPIC,
    label: "Topic trong Nhóm (Forum Topics)",
    description: "Gửi vào đúng 1 Topic cụ thể trong nhóm có bật Topics (dùng Chat ID của nhóm + Topic ID).",
  },
  {
    value: TELEGRAM_TARGET_TYPE.CHANNEL_COMMENT,
    label: "Bình luận (Comments) của 1 bài trong Channel",
    description: "Gửi vào mục bình luận của 1 bài đăng Channel qua Nhóm thảo luận gắn kèm (Discussion Group).",
  },
];

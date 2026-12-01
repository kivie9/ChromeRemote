import type { AiProfile, AiProvider, DetectedCli } from "../types";

export type PresetCategory = "cloud" | "cli" | "local";

export interface PresetDef {
  key: string;
  label: string;
  group: "api" | "cli";
  category: PresetCategory;
  badge?: string;
  description: string;
  suggestedModels?: string[];
  cliDetectId?: string;
  create: () => Omit<AiProfile, "id">;
}

export const AI_PRESETS: readonly PresetDef[] = [
  {
    key: "gemini",
    label: "Google Gemini API",
    group: "api",
    category: "cloud",
    badge: "Free tier",
    description: "Nhanh, hỗ trợ tiếng Việt tốt, có hạn mức miễn phí qua Google AI Studio.",
    suggestedModels: ["gemini-3.5-flash-lite", "gemini-3.5-flash", "gemini-3.1-pro"],
    create: () => ({
      name: "Google Gemini API",
      enabled: true,
      provider: "gemini",
      api_key: "",
      base_url: "https://generativelanguage.googleapis.com/v1beta",
      model: "gemini-3.5-flash-lite",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "openrouter",
    label: "OpenRouter",
    group: "api",
    category: "cloud",
    badge: "Đa model",
    description: "1 API key dùng được hàng trăm model (có cả model :free).",
    suggestedModels: [
      "openrouter/free",
      "google/gemini-3.5-flash-lite",
      "deepseek/deepseek-v4.1-flash",
      "openai/gpt-4o-mini",
    ],
    create: () => ({
      name: "OpenRouter",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "https://openrouter.ai/api/v1",
      model: "google/gemini-3.5-flash-lite",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "groq",
    label: "Groq",
    group: "api",
    category: "cloud",
    badge: "Free · Siêu nhanh",
    description: "Phản hồi cực nhanh, có free tier hào phóng cho Llama & GPT-OSS.",
    suggestedModels: [
      "llama-3.3-70b-versatile",
      "llama-3.1-8b-instant",
      "openai/gpt-oss-120b",
      "openai/gpt-oss-20b",
    ],
    create: () => ({
      name: "Groq API",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "https://api.groq.com/openai/v1",
      model: "llama-3.3-70b-versatile",
      cli_command: "",
      cli_args: "",
      timeout_sec: 35,
    }),
  },
  {
    key: "openai",
    label: "ChatGPT / OpenAI",
    group: "api",
    category: "cloud",
    badge: "Ổn định",
    description: "API chính thức từ OpenAI (GPT-4o-mini, GPT-4.1-mini).",
    suggestedModels: ["gpt-4o-mini", "gpt-4.1-mini", "gpt-4.1-nano", "gpt-4.1"],
    create: () => ({
      name: "OpenAI (ChatGPT) API",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "https://api.openai.com/v1",
      model: "gpt-4o-mini",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "anthropic",
    label: "Claude API",
    group: "api",
    category: "cloud",
    badge: "Chất lượng cao",
    description: "API chính thức từ Anthropic, hiểu ngữ cảnh & văn phong sâu.",
    suggestedModels: ["claude-haiku-5-5", "claude-sonnet-5-5", "claude-opus-5-5"],
    create: () => ({
      name: "Anthropic Claude API",
      enabled: true,
      provider: "anthropic",
      api_key: "",
      base_url: "https://api.anthropic.com/v1",
      model: "claude-haiku-5-5",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "cloudflare",
    label: "Cloudflare Workers AI",
    group: "api",
    category: "cloud",
    badge: "Free 10k/ngày",
    description: "Chạy model open-source trên hạ tầng Cloudflare (cần Account ID + Token).",
    suggestedModels: [
      "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
      "@cf/meta/llama-3.1-8b-instruct",
      "@cf/qwen/qwen3-30b-a3b-fp8",
    ],
    create: () => ({
      name: "Cloudflare Workers AI",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "https://api.cloudflare.com/client/v4/accounts/<ACCOUNT_ID>/ai/v1",
      model: "@cf/meta/llama-3.3-70b-instruct-fp8-fast",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "opencode",
    label: "OpenCode Zen",
    group: "api",
    category: "cloud",
    badge: "Zen API",
    description: "Endpoint API chính thức từ OpenCode Zen (tương thích chuẩn OpenAI).",
    suggestedModels: [
      "big-pickle",
      "deepseek-v4.1-flash-free",
      "mimo-v2.6-flash-free",
      "claude-sonnet-5-5",
    ],
    create: () => ({
      name: "OpenCode Zen API",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "https://opencode.ai/zen/v1",
      model: "big-pickle",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "deepseek",
    label: "DeepSeek",
    group: "api",
    category: "cloud",
    badge: "Giá rẻ",
    description: "Chi phí cực thấp, hỗ trợ tiếng Việt tốt.",
    suggestedModels: ["deepseek-chat", "deepseek-reasoner", "deepseek-flash", "deepseek-v4-pro"],
    create: () => ({
      name: "DeepSeek API",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "https://api.deepseek.com/v1",
      model: "deepseek-chat",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "custom_api",
    label: "Custom API",
    group: "api",
    category: "cloud",
    badge: "Tự nhập URL",
    description: "Tự dán link API bất kỳ (Cerebras, SambaNova, GitHub Models, proxy riêng...).",
    create: () => ({
      name: "Custom API",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "",
      cli_args: "",
      timeout_sec: 45,
    }),
  },
  {
    key: "ollama",
    label: "Ollama (Local)",
    group: "api",
    category: "local",
    badge: "Offline · Free",
    description: "Chạy model ngay trên máy qua Ollama (mặc định 127.0.0.1:11434).",
    suggestedModels: ["qwen2.5:7b", "llama3.2:3b", "gemma3:4b"],
    create: () => ({
      name: "Ollama (Local)",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "http://127.0.0.1:11434/v1",
      model: "qwen2.5:7b",
      cli_command: "",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "lmstudio",
    label: "LM Studio (Local)",
    group: "api",
    category: "local",
    badge: "Offline · Free",
    description: "Kết nối tới Local Server của LM Studio (mặc định 127.0.0.1:1234).",
    suggestedModels: ["local-model"],
    create: () => ({
      name: "LM Studio (Local)",
      enabled: true,
      provider: "openai_compatible",
      api_key: "",
      base_url: "http://127.0.0.1:1234/v1",
      model: "local-model",
      cli_command: "",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_claude",
    label: "Claude Code CLI",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_claude",
    description: "Dùng phiên đăng nhập Claude Code sẵn có trên máy (claude -p).",
    create: () => ({
      name: "Claude Code CLI",
      enabled: true,
      provider: "cli_claude",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "claude",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_gemini",
    label: "Gemini CLI",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_gemini",
    description: "Dùng tài khoản Google đã đăng nhập trong Gemini CLI (có hạn mức free).",
    create: () => ({
      name: "Gemini CLI",
      enabled: true,
      provider: "cli_gemini",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "gemini",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_codex",
    label: "Codex CLI",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_codex",
    description: "Dùng phiên đăng nhập ChatGPT / OpenAI trong Codex CLI (codex exec).",
    create: () => ({
      name: "Codex CLI",
      enabled: true,
      provider: "cli_codex",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "codex",
      cli_args: "",
      timeout_sec: 120,
    }),
  },
  {
    key: "cli_opencode",
    label: "OpenCode CLI",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_opencode",
    description: "Chạy không tương tác qua lệnh opencode run.",
    create: () => ({
      name: "OpenCode CLI",
      enabled: true,
      provider: "cli_opencode",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "opencode",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_copilot",
    label: "GitHub Copilot CLI",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_copilot",
    description: "Dùng gói GitHub Copilot sẵn có qua lệnh copilot -s -p.",
    create: () => ({
      name: "GitHub Copilot CLI",
      enabled: true,
      provider: "cli_copilot",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "copilot",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_qwen",
    label: "Qwen Code CLI",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_qwen",
    description: "Dùng tài khoản Qwen OAuth sẵn có qua lệnh qwen -p.",
    create: () => ({
      name: "Qwen Code CLI",
      enabled: true,
      provider: "cli_qwen",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "qwen",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_agy",
    label: "Antigravity CLI (agy)",
    group: "cli",
    category: "cli",
    cliDetectId: "cli_agy",
    description: "Gọi CLI Antigravity (agy) đã cài trên máy.",
    create: () => ({
      name: "Antigravity CLI (agy)",
      enabled: true,
      provider: "cli_agy",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "agy",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
  {
    key: "cli_custom",
    label: "Custom CLI",
    group: "cli",
    category: "cli",
    badge: "Tự nhập lệnh",
    description: "Gọi bất kỳ file .exe / .cmd / script nào trên máy.",
    create: () => ({
      name: "Custom CLI",
      enabled: true,
      provider: "cli_custom",
      api_key: "",
      base_url: "",
      model: "",
      cli_command: "",
      cli_args: "",
      timeout_sec: 90,
    }),
  },
];

export const CLOUD_API_PRESETS = AI_PRESETS.filter((p) => p.category === "cloud");
export const LOCAL_API_PRESETS = AI_PRESETS.filter((p) => p.category === "local");
export const CLI_PRESETS = AI_PRESETS.filter((p) => p.category === "cli");

export const isCliProvider = (p: AiProvider): boolean => p.startsWith("cli_");

export const isLocalBaseUrl = (baseUrl: string): boolean => {
  const lower = baseUrl.toLowerCase();
  return lower.includes("127.0.0.1") || lower.includes("localhost");
};

export const isCloudflareBaseUrl = (baseUrl: string): boolean => {
  const lower = baseUrl.toLowerCase();
  return lower.includes("cloudflare.com") || lower.includes("<account_id>");
};

const PROVIDER_LABELS: Record<AiProvider, string> = {
  gemini: "Google Gemini API",
  openai_compatible: "OpenAI-Compatible API",
  anthropic: "Anthropic Claude API",
  cli_gemini: "Gemini CLI",
  cli_codex: "Codex CLI",
  cli_claude: "Claude Code CLI",
  cli_opencode: "OpenCode CLI",
  cli_copilot: "GitHub Copilot CLI",
  cli_qwen: "Qwen Code CLI",
  cli_agy: "Antigravity CLI (agy)",
  cli_custom: "Custom CLI",
};

export function providerLabel(p: AiProvider): string {
  return PROVIDER_LABELS[p];
}

const DEFAULT_PRESET_KEY_BY_PROVIDER: Record<AiProvider, string> = {
  gemini: "gemini",
  anthropic: "anthropic",
  openai_compatible: "openrouter",
  cli_gemini: "cli_gemini",
  cli_codex: "cli_codex",
  cli_claude: "cli_claude",
  cli_opencode: "cli_opencode",
  cli_copilot: "cli_copilot",
  cli_qwen: "cli_qwen",
  cli_agy: "cli_agy",
  cli_custom: "cli_custom",
};

export function defaultFieldsForProvider(p: AiProvider): Partial<AiProfile> {
  const key = DEFAULT_PRESET_KEY_BY_PROVIDER[p];
  const preset = AI_PRESETS.find((item) => item.key === key);
  if (!preset) return {};
  const { base_url, model, cli_command, cli_args, timeout_sec } = preset.create();
  return { base_url, model, cli_command, cli_args, timeout_sec };
}

/** Danh sách host API cloud đã cố định endpoint (nguồn sự thật duy nhất). */
export const KNOWN_CLOUD_HOST_PRESETS: ReadonlyArray<{
  host: string;
  presetKey: string;
  fixedEndpoint: boolean;
}> = [
  { host: "generativelanguage.googleapis.com", presetKey: "gemini", fixedEndpoint: true },
  { host: "api.anthropic.com", presetKey: "anthropic", fixedEndpoint: true },
  { host: "openrouter.ai", presetKey: "openrouter", fixedEndpoint: true },
  { host: "api.groq.com", presetKey: "groq", fixedEndpoint: true },
  { host: "api.openai.com", presetKey: "openai", fixedEndpoint: true },
  { host: "api.deepseek.com", presetKey: "deepseek", fixedEndpoint: true },
  { host: "opencode.ai", presetKey: "opencode", fixedEndpoint: true },
  { host: "cloudflare.com", presetKey: "cloudflare", fixedEndpoint: false },
];

export const LOCAL_HOST_PRESETS: ReadonlyArray<{ host: string; presetKey: string }> = [
  { host: "11434", presetKey: "ollama" },
  { host: "1234", presetKey: "lmstudio" },
];

export function isKnownFixedApiHost(baseUrl: string): boolean {
  const lower = baseUrl.trim().toLowerCase();
  return KNOWN_CLOUD_HOST_PRESETS.some(
    (entry) => entry.fixedEndpoint && lower.includes(entry.host)
  );
}

export const AI_PROVIDER_SELECT_GROUPS: ReadonlyArray<{
  label: string;
  providers: ReadonlyArray<AiProvider>;
}> = [
  {
    label: "HTTP API (Dùng API Key / Local)",
    providers: ["gemini", "openai_compatible", "anthropic"],
  },
  {
    label: "CLI trên máy (Dùng tài khoản đã đăng nhập)",
    providers: [
      "cli_gemini",
      "cli_codex",
      "cli_claude",
      "cli_opencode",
      "cli_copilot",
      "cli_qwen",
      "cli_agy",
      "cli_custom",
    ],
  },
];

/** Gợi ý nhanh các model phổ biến khớp với nguồn AI đang chọn. */
export function getSuggestedModels(profile: AiProfile): string[] {
  if (isCliProvider(profile.provider)) return [];
  if (profile.provider === "gemini") {
    return AI_PRESETS.find((p) => p.key === "gemini")?.suggestedModels ?? [];
  }
  if (profile.provider === "anthropic") {
    return AI_PRESETS.find((p) => p.key === "anthropic")?.suggestedModels ?? [];
  }
  const lower = profile.base_url.toLowerCase();
  const hostEntries = [...KNOWN_CLOUD_HOST_PRESETS, ...LOCAL_HOST_PRESETS];
  for (const { host, presetKey } of hostEntries) {
    if (lower.includes(host)) {
      return AI_PRESETS.find((p) => p.key === presetKey)?.suggestedModels ?? [];
    }
  }
  return [];
}

export interface ProfileReadiness {
  tone: "ok" | "warn" | "off";
  label: string;
}

/** Đánh giá nhanh trạng thái sẵn sàng của 1 nguồn AI để hiển thị trực quan. */
export function getProfileReadiness(
  profile: AiProfile,
  detectedCli?: DetectedCli
): ProfileReadiness {
  if (!profile.enabled) {
    return { tone: "off", label: "Đang tắt" };
  }
  if (isCliProvider(profile.provider)) {
    if (profile.provider === "cli_custom") {
      return profile.cli_command.trim()
        ? { tone: "ok", label: profile.cli_command.trim() }
        : { tone: "warn", label: "Chưa nhập lệnh CLI" };
    }
    if (detectedCli) {
      return detectedCli.available
        ? { tone: "ok", label: "CLI sẵn sàng" }
        : { tone: "warn", label: `Chưa cài (${detectedCli.command})` };
    }
    return { tone: "ok", label: profile.cli_command || "CLI" };
  }

  const base = profile.base_url.trim();
  const baseLower = base.toLowerCase();
  const local = isLocalBaseUrl(base);

  if (!base && profile.provider === "openai_compatible") {
    return { tone: "warn", label: "Thiếu Base URL" };
  }
  if (baseLower.includes("<account_id>") || baseLower.includes("{account_id}")) {
    return { tone: "warn", label: "Chưa thay Account ID" };
  }
  if (!profile.model.trim()) {
    return { tone: "warn", label: "Chưa nhập Model" };
  }
  if (!local && !profile.api_key.trim()) {
    const isKnownCloud = KNOWN_CLOUD_HOST_PRESETS.some((entry) =>
      baseLower.includes(entry.host)
    );
    const isCustomOpenAi = profile.provider === "openai_compatible" && !isKnownCloud;
    if (!isCustomOpenAi) {
      return { tone: "warn", label: "Thiếu API Key" };
    }
  }

  return { tone: "ok", label: profile.model.trim() };
}

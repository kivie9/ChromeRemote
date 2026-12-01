import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Cpu,
  Eye,
  EyeOff,
  PlugZap,
  Power,
  RefreshCw,
  Terminal,
  Trash2,
} from "lucide-react";
import {
  AI_PROVIDER_SELECT_GROUPS,
  defaultFieldsForProvider,
  getSuggestedModels,
  isCliProvider,
  isCloudflareBaseUrl,
  isKnownFixedApiHost,
  isLocalBaseUrl,
  providerLabel,
} from "../../constants/aiPresets";
import { AI_TIMEOUT_LIMITS } from "../../constants/defaults";
import { api } from "../../lib/api";
import type { AiProfile, AiProvider, DetectedCli } from "../../types";
import { formatError } from "../../utils/error";
import { omitKey } from "../../utils/object";

interface AiProfileEditorProps {
  profile: AiProfile;
  rankIndex: number;
  canRemove: boolean;
  testing: boolean;
  scanningClis: boolean;
  testResult?: { ok: boolean; text: string };
  detectedCli?: DetectedCli;
  onUpdate: (patch: Partial<AiProfile>) => void;
  onTest: () => void;
  onRemove: () => void;
  onScanClis: () => void;
}

function protocolExplanation(provider: AiProvider): string {
  switch (provider) {
    case "openai_compatible":
      return "Chuẩn OpenAI (/chat/completions và /responses). Dùng cho ChatGPT, OpenRouter, Groq, DeepSeek, Cloudflare, Ollama và hầu hết Custom API.";
    case "gemini":
      return "Chuẩn riêng của Google AI Studio (:generateContent). Chỉ chọn khi dùng API Key lấy trực tiếp từ Google.";
    case "anthropic":
      return "Chuẩn riêng của Anthropic (/v1/messages). Chỉ chọn khi dùng API Key lấy trực tiếp từ Anthropic Console.";
    case "cli_custom":
      return "Gọi một lệnh hoặc script tùy ý trên máy để đánh giá bài viết (không cần API Key).";
    default:
      return "Gọi trực tiếp công cụ CLI đã cài và đăng nhập sẵn trên máy (không cần API Key).";
  }
}

export function AiProfileCard({
  profile,
  rankIndex,
  canRemove,
  testing,
  scanningClis,
  testResult,
  detectedCli,
  onUpdate,
  onTest,
  onRemove,
  onScanClis,
}: AiProfileEditorProps) {
  const [showKey, setShowKey] = useState(false);
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [fetchedModelsById, setFetchedModelsById] = useState<Record<string, string[]>>({});
  const [loadingModelsId, setLoadingModelsId] = useState<string | null>(null);
  const [modelsErrorById, setModelsErrorById] = useState<Record<string, string>>({});
  const [modelFilter, setModelFilter] = useState("");

  useEffect(() => {
    setShowKey(false);
    setShowAdvanced(false);
    setModelFilter("");
  }, [profile.id]);

  const isCli = isCliProvider(profile.provider);
  const isCustomCli = profile.provider === "cli_custom";
  const isLocalApi = !isCli && isLocalBaseUrl(profile.base_url);
  const isCloudflareApi = !isCli && isCloudflareBaseUrl(profile.base_url);
  const isKnownFixedApi = !isCli && isKnownFixedApiHost(profile.base_url);
  const showBaseUrlDirectly = !isCli && (!isKnownFixedApi || isLocalApi || isCloudflareApi);

  const suggestedModels = useMemo(() => getSuggestedModels(profile), [profile]);
  const fetchedModels = fetchedModelsById[profile.id] ?? [];
  const loadingModels = loadingModelsId === profile.id;
  const modelsError = modelsErrorById[profile.id];

  const filteredFetchedModels = useMemo(() => {
    const q = modelFilter.trim().toLowerCase();
    if (!q) return fetchedModels;
    return fetchedModels.filter((m) => m.toLowerCase().includes(q));
  }, [fetchedModels, modelFilter]);

  const handleFetchModels = async () => {
    if (loadingModels || isCli) return;
    const targetId = profile.id;
    setLoadingModelsId(targetId);
    setModelsErrorById((prev) => omitKey(prev, targetId));
    try {
      const list = await api.fetchAiModels(profile);
      setFetchedModelsById((prev) => ({ ...prev, [targetId]: list }));
      setModelFilter("");
    } catch (err) {
      setModelsErrorById((prev) => ({ ...prev, [targetId]: formatError(err) }));
    } finally {
      setLoadingModelsId((cur) => (cur === targetId ? null : cur));
    }
  };

  return (
    <div className="ai-editor-card">
      <div className="ai-editor-header">
        <div className="row-inline min-w-0 flex-1">
          <span
            className={`mono rank-pill shrink-0 ${
              rankIndex === 0 && profile.enabled ? "rank-pill-primary" : ""
            }`}
          >
            #{rankIndex + 1}
          </span>
          <span className={`kind-pill shrink-0 ${isCli ? "kind-pill-cli" : "kind-pill-api"}`}>
            {isCli ? <Terminal size={11} /> : <Cpu size={11} />}
            {isCli ? "CLI" : "API"}
          </span>
          <strong
            className="truncate-text"
            title={profile.name || providerLabel(profile.provider)}
          >
            {profile.name || providerLabel(profile.provider)}
          </strong>
        </div>

        <div className="row-inline-xs shrink-0">
          <span className={`tag ${profile.enabled ? "tag-success" : "tag-neutral"}`}>
            {profile.enabled ? "Đang bật" : "Đang tắt"}
          </span>

          <button
            type="button"
            className="btn btn-sm"
            onClick={() => onUpdate({ enabled: !profile.enabled })}
            title={profile.enabled ? "Tạm tắt nguồn AI này" : "Bật nguồn AI này"}
          >
            <Power size={12} />
            {profile.enabled ? "Tắt" : "Bật"}
          </button>

          <button
            type="button"
            className="btn btn-sm btn-primary"
            disabled={testing}
            onClick={onTest}
            title="Kiểm tra kết nối nguồn AI này"
          >
            <PlugZap size={12} />
            {testing ? "Đang test..." : "Test kết nối"}
          </button>

          <button
            type="button"
            className="btn btn-sm btn-ghost"
            disabled={!canRemove}
            onClick={onRemove}
            title={canRemove ? "Xóa nguồn AI này" : "Cần giữ ít nhất 1 nguồn AI"}
          >
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      <div className="ai-editor-body">
          {/* Trạng thái nhận diện CLI */}
          {isCli && !isCustomCli && (
            <div
              className={`cli-detect-banner ${
                detectedCli?.available ? "cli-detect-ok" : "cli-detect-warn"
              }`}
            >
              <div className="row-inline min-w-0 flex-1">
                {detectedCli?.available ? (
                  <>
                    <CheckCircle2 size={14} className="text-success shrink-0" />
                    <span className="truncate-text">
                      Đã sẵn sàng: <span className="mono">{detectedCli.path}</span>
                    </span>
                  </>
                ) : (
                  <>
                    <AlertTriangle size={14} className="shrink-0" />
                    <span>
                      Chưa tìm thấy lệnh{" "}
                      <span className="mono">
                        {profile.cli_command || detectedCli?.command || profile.provider}
                      </span>{" "}
                      trên máy. Hãy cài đặt hoặc bấm Quét lại.
                    </span>
                  </>
                )}
              </div>
              <button
                type="button"
                className="btn btn-sm shrink-0"
                disabled={scanningClis}
                onClick={onScanClis}
              >
                <RefreshCw size={12} className={scanningClis ? "spin" : ""} />
                {scanningClis ? "Đang quét..." : "Quét lại"}
              </button>
            </div>
          )}

          {/* Các trường cấu hình thiết yếu */}
          <div className="stack-md">
            <div className="field">
              <label>Tên gợi nhớ (để phân biệt khi thêm nhiều nguồn cùng loại)</label>
              <input
                className="input"
                value={profile.name}
                onChange={(e) => onUpdate({ name: e.target.value })}
                placeholder="VD: Gemini Key chính, Gemini Key phụ, Groq Free..."
              />
            </div>

            {!isCli && showBaseUrlDirectly && (
              <div className="field">
                <label>
                  {isCloudflareApi
                    ? "Endpoint Base URL (thay <ACCOUNT_ID> bằng Cloudflare Account ID)"
                    : isLocalApi
                    ? "Endpoint Base URL (Local)"
                    : "Endpoint Base URL (chuẩn OpenAI /v1 hoặc link /chat/completions)"}
                </label>
                <input
                  className="input mono"
                  value={profile.base_url}
                  onChange={(e) => onUpdate({ base_url: e.target.value })}
                  placeholder={
                    isCloudflareApi
                      ? "https://api.cloudflare.com/client/v4/accounts/<ACCOUNT_ID>/ai/v1"
                      : isLocalApi
                      ? "http://127.0.0.1:11434/v1"
                      : "https://api.example.com/v1"
                  }
                />
              </div>
            )}

            {!isCli && (
              <div className="field">
                <label>
                  {isLocalApi
                    ? "API Key (tùy chọn — thường để trống với Local)"
                    : isCloudflareApi
                    ? "Cloudflare API Token"
                    : "API Key"}
                </label>
                <div className="input-with-action">
                  <input
                    className="input mono"
                    type={showKey ? "text" : "password"}
                    value={profile.api_key}
                    onChange={(e) => onUpdate({ api_key: e.target.value })}
                    placeholder={
                      isLocalApi
                        ? "Để trống nếu không yêu cầu"
                        : isCloudflareApi
                        ? "Dán Cloudflare Workers AI API Token..."
                        : "Dán API Key vào đây..."
                    }
                  />
                  <button
                    type="button"
                    className="btn btn-ghost btn-sm input-action-btn"
                    onClick={() => setShowKey((v) => !v)}
                    title={showKey ? "Ẩn API Key" : "Hiện API Key"}
                  >
                    {showKey ? <EyeOff size={14} /> : <Eye size={14} />}
                  </button>
                </div>
              </div>
            )}

            {isCustomCli && (
              <div className="form-grid">
                <div className="field">
                  <label>Lệnh CLI (hoặc đường dẫn .exe / .cmd / .ps1)</label>
                  <input
                    className="input mono"
                    value={profile.cli_command}
                    onChange={(e) => onUpdate({ cli_command: e.target.value })}
                    placeholder="VD: opencode / ollama / python"
                  />
                </div>
                <div className="field">
                  <label>Tham số lệnh (hỗ trợ {"{prompt}"} và {"{model}"})</label>
                  <input
                    className="input mono"
                    value={profile.cli_args}
                    onChange={(e) => onUpdate({ cli_args: e.target.value })}
                    placeholder='VD: run qwen2.5:7b hoặc --prompt "{prompt}"'
                  />
                </div>
              </div>
            )}

            <div className="field">
              <div className="model-label-row">
                <label>
                  {isCli ? "Model (tùy chọn — để trống dùng mặc định của CLI)" : "Model"}
                </label>
                {!isCli && (
                  <button
                    type="button"
                    className="btn btn-sm"
                    disabled={loadingModels}
                    onClick={handleFetchModels}
                    title="Gọi API của nhà cung cấp để lấy danh sách model đang khả dụng"
                  >
                    <RefreshCw size={12} className={loadingModels ? "spin" : ""} />
                    {loadingModels ? "Đang tải..." : "Tải danh sách model"}
                  </button>
                )}
              </div>
              <input
                className="input mono"
                value={profile.model}
                onChange={(e) => onUpdate({ model: e.target.value })}
                placeholder={isCli ? "Để trống dùng mặc định" : "VD: gemini-3.5-flash-lite"}
              />
              {modelsError && (
                <div className="alert-banner alert-danger">{modelsError}</div>
              )}
              {fetchedModels.length > 0 ? (
                <div className="fetched-models-box">
                  <div className="fetched-models-head">
                    <span className="text-xs text-muted">
                      Đã tải <strong>{fetchedModels.length}</strong> model từ API
                      {modelFilter.trim()
                        ? ` (khớp ${filteredFetchedModels.length})`
                        : ""}
                    </span>
                    {fetchedModels.length > AI_TIMEOUT_LIMITS.MODELS_SEARCH_THRESHOLD && (
                      <input
                        className="input mono fetched-models-search"
                        value={modelFilter}
                        onChange={(e) => setModelFilter(e.target.value)}
                        placeholder="Lọc model (vd: free, llama)..."
                      />
                    )}
                  </div>
                  <div className="fetched-models-list">
                    {filteredFetchedModels.length > 0 ? (
                      filteredFetchedModels.map((m) => (
                        <button
                          key={m}
                          type="button"
                          className={`model-chip mono ${
                            profile.model.trim() === m ? "model-chip-active" : ""
                          }`}
                          onClick={() => onUpdate({ model: m })}
                        >
                          {m}
                        </button>
                      ))
                    ) : (
                      <span className="text-xs text-muted">
                        Không có model nào khớp bộ lọc.
                      </span>
                    )}
                  </div>
                </div>
              ) : (
                suggestedModels.length > 0 && (
                  <div className="model-chips">
                    <span className="text-xs text-muted">Chọn nhanh:</span>
                    {suggestedModels.map((m) => (
                      <button
                        key={m}
                        type="button"
                        className={`model-chip mono ${
                          profile.model.trim() === m ? "model-chip-active" : ""
                        }`}
                        onClick={() => onUpdate({ model: m })}
                      >
                        {m}
                      </button>
                    ))}
                  </div>
                )
              )}
            </div>
          </div>

          {testResult && (
            <div className={`alert-banner ${testResult.ok ? "alert-success" : "alert-danger"}`}>
              {testResult.text}
            </div>
          )}

          {/* Tùy chọn nâng cao thu gọn */}
          <div>
            <button
              type="button"
              className="btn btn-ghost btn-sm advanced-toggle"
              onClick={() => setShowAdvanced((v) => !v)}
            >
              {showAdvanced ? <ChevronUp size={13} /> : <ChevronDown size={13} />}
              Tùy chọn nâng cao (Định dạng kết nối, {isCli ? "lệnh CLI, " : "Base URL, "}timeout)
            </button>

            {showAdvanced && (
              <div className="form-grid advanced-grid">
                <div className="field">
                  <label>Timeout (giây)</label>
                  <input
                    className="input tabular"
                    type="number"
                    min={AI_TIMEOUT_LIMITS.MIN_SEC}
                    max={AI_TIMEOUT_LIMITS.MAX_SEC}
                    value={profile.timeout_sec}
                    onChange={(e) =>
                      onUpdate({
                        timeout_sec:
                          Number(e.target.value) ||
                          (isCli
                            ? AI_TIMEOUT_LIMITS.DEFAULT_CLI_SEC
                            : AI_TIMEOUT_LIMITS.DEFAULT_HTTP_SEC),
                      })
                    }
                  />
                </div>

                <div className="field full">
                  <label>Định dạng kết nối (thường không cần đổi — đã chọn sẵn)</label>
                  <select
                    className="select"
                    value={profile.provider}
                    onChange={(e) => {
                      const nextProv = e.target.value as AiProvider;
                      onUpdate({
                        provider: nextProv,
                        name: providerLabel(nextProv),
                        ...defaultFieldsForProvider(nextProv),
                      });
                    }}
                  >
                    {AI_PROVIDER_SELECT_GROUPS.map((group) => (
                      <optgroup key={group.label} label={group.label}>
                        {group.providers.map((prov) => (
                          <option key={prov} value={prov}>
                            {providerLabel(prov)}
                          </option>
                        ))}
                      </optgroup>
                    ))}
                  </select>
                  <div className="field-hint">{protocolExplanation(profile.provider)}</div>
                </div>

                {!isCli && !showBaseUrlDirectly && (
                  <div className="field full">
                    <label>Endpoint Base URL</label>
                    <input
                      className="input mono"
                      value={profile.base_url}
                      onChange={(e) => onUpdate({ base_url: e.target.value })}
                      placeholder="https://openrouter.ai/api/v1"
                    />
                  </div>
                )}

                {isCli && !isCustomCli && (
                  <>
                    <div className="field">
                      <label>Đường dẫn / Lệnh CLI tùy chỉnh</label>
                      <input
                        className="input mono"
                        value={profile.cli_command}
                        onChange={(e) => onUpdate({ cli_command: e.target.value })}
                        placeholder="claude / gemini / codex / opencode / copilot / qwen / agy"
                      />
                    </div>
                    <div className="field">
                      <label>Tham số bổ sung (hỗ trợ {"{prompt}"} và {"{model}"})</label>
                      <input
                        className="input mono"
                        value={profile.cli_args}
                        onChange={(e) => onUpdate({ cli_args: e.target.value })}
                        placeholder="Tùy chọn, thường để trống"
                      />
                    </div>
                  </>
                )}
              </div>
            )}
          </div>
      </div>
    </div>
  );
}

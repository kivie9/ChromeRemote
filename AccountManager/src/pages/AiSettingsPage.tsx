import { useEffect, useMemo, useState } from "react";
import { ArrowDown, ArrowUp, Plus, Save } from "lucide-react";
import { AiPresetPicker } from "../components/settings/AiPresetPicker";
import { AiProfileCard } from "../components/settings/AiProfileCard";
import { AiPromptsSection } from "../components/settings/AiPromptsSection";
import { HelpTip } from "../components/ui/HelpTip";
import {
  getProfileReadiness,
  isCliProvider,
  providerLabel,
  type PresetDef,
} from "../constants/aiPresets";
import { DEFAULT_AI_PROMPTS, STORAGE_KEYS } from "../constants/defaults";
import {
  AI_CONFIG_TAB,
  AI_CONFIG_TAB_OPTIONS,
  VALID_AI_CONFIG_TABS,
} from "../constants/statusMaps";
import { usePersistedState } from "../hooks/usePersistedState";
import { api } from "../lib/api";
import type {
  AiConfigTab,
  AiProfile,
  AiPromptConfig,
  AppSettings,
  DetectedCli,
} from "../types";
import { formatError } from "../utils/error";
import { omitKey } from "../utils/object";

interface Props {
  settings: AppSettings;
  onSaved: (s: AppSettings) => void;
  onNotify: (msg: string) => void;
}

export function AiSettingsPage({ settings, onSaved, onNotify }: Props) {
  const [activeTab, setActiveTab] = usePersistedState<AiConfigTab>(
    STORAGE_KEYS.AI_CONFIG_TAB,
    AI_CONFIG_TAB.PROVIDERS,
    VALID_AI_CONFIG_TABS
  );
  const [form, setForm] = useState<AppSettings>(settings);
  const [dirty, setDirty] = useState(false);
  const [detectedClis, setDetectedClis] = useState<DetectedCli[]>([]);
  const [scanningClis, setScanningClis] = useState(false);
  const [selectedId, setSelectedId] = useState<string>("");
  const [showPicker, setShowPicker] = useState(false);
  const [testingId, setTestingId] = useState<string | null>(null);
  const [testResults, setTestResults] = useState<Record<string, { ok: boolean; text: string }>>({});

  useEffect(() => {
    if (!dirty) {
      setForm(settings);
    }
  }, [settings, dirty]);

  useEffect(() => {
    const profiles = form.ai_profiles;
    if (!profiles.length) {
      if (selectedId) setSelectedId("");
      return;
    }
    if (!profiles.some((p) => p.id === selectedId)) {
      const firstEnabled = profiles.find((p) => p.enabled) ?? profiles[0];
      setSelectedId(firstEnabled.id);
    }
  }, [form.ai_profiles, selectedId]);

  useEffect(() => {
    setScanningClis(true);
    api
      .detectAiClis()
      .then(setDetectedClis)
      .catch(() => setDetectedClis([]))
      .finally(() => setScanningClis(false));
  }, []);

  const refreshClis = async () => {
    if (scanningClis) return;
    setScanningClis(true);
    try {
      const list = await api.detectAiClis();
      setDetectedClis(list);
      const found = list.filter((c) => c.available);
      if (found.length > 0) {
        onNotify(
          `Đã quét CLI: tìm thấy ${found.length} công cụ (${found.map((c) => c.command).join(", ")})`
        );
      } else {
        onNotify("Đã quét CLI: chưa tìm thấy công cụ CLI nào trên máy.");
      }
    } catch (err) {
      onNotify(`Lỗi quét CLI: ${formatError(err)}`);
    } finally {
      setScanningClis(false);
    }
  };

  const cliMap = useMemo(
    () => Object.fromEntries(detectedClis.map((c) => [c.id, c])),
    [detectedClis]
  );

  const selectedIndex = useMemo(() => {
    const idx = form.ai_profiles.findIndex((p) => p.id === selectedId);
    return idx >= 0 ? idx : 0;
  }, [form.ai_profiles, selectedId]);

  const selectedProfile = form.ai_profiles[selectedIndex] ?? null;

  const readyProfileCount = useMemo(
    () =>
      form.ai_profiles.filter((p) => {
        const det = isCliProvider(p.provider) ? cliMap[p.provider] : undefined;
        return getProfileReadiness(p, det).tone === "ok";
      }).length,
    [form.ai_profiles, cliMap]
  );

  const patchForm = (patch: Partial<AppSettings>) => {
    setDirty(true);
    setForm((prev) => ({ ...prev, ...patch }));
  };

  const patchPrompts = (patch: Partial<AiPromptConfig>) => {
    setDirty(true);
    setForm((prev) => ({
      ...prev,
      ai_prompts: { ...prev.ai_prompts, ...patch },
    }));
  };

  const resetAllPrompts = () => {
    setDirty(true);
    setForm((prev) => ({
      ...prev,
      ai_prompts: { ...DEFAULT_AI_PROMPTS },
    }));
    onNotify("Đã khôi phục toàn bộ prompt về mặc định (nhớ bấm Lưu cấu hình)");
  };

  const updateProfile = (id: string, patch: Partial<AiProfile>) => {
    setDirty(true);
    setForm((prev) => ({
      ...prev,
      ai_profiles: prev.ai_profiles.map((p) => (p.id === id ? { ...p, ...patch } : p)),
    }));
  };

  const addPreset = (preset: PresetDef) => {
    const id = `ai-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    const baseData = preset.create();
    const baseName = baseData.name.trim() || preset.label;
    const existingNames = new Set(form.ai_profiles.map((p) => p.name.trim().toLowerCase()));
    let finalName = baseName;
    if (existingNames.has(finalName.toLowerCase())) {
      let n = 2;
      while (existingNames.has(`${baseName} #${n}`.toLowerCase())) {
        n += 1;
      }
      finalName = `${baseName} #${n}`;
    }
    const newProfile: AiProfile = { id, ...baseData, name: finalName };
    setDirty(true);
    setForm((prev) => ({
      ...prev,
      ai_profiles: [...prev.ai_profiles, newProfile],
    }));
    setSelectedId(id);
    setShowPicker(false);
  };

  const removeProfile = (id: string) => {
    if (form.ai_profiles.length <= 1) {
      onNotify("Cần giữ lại ít nhất 1 cấu hình AI.");
      return;
    }
    const remaining = form.ai_profiles.filter((p) => p.id !== id);
    setDirty(true);
    setForm((prev) => ({
      ...prev,
      ai_profiles: prev.ai_profiles.filter((p) => p.id !== id),
    }));
    if (selectedId === id) {
      const fallback = remaining.find((p) => p.enabled) ?? remaining[0];
      if (fallback) setSelectedId(fallback.id);
    }
  };

  const moveProfile = (index: number, delta: -1 | 1) => {
    setDirty(true);
    setForm((prev) => {
      const next = [...prev.ai_profiles];
      const target = index + delta;
      if (target < 0 || target >= next.length) return prev;
      [next[index], next[target]] = [next[target], next[index]];
      return { ...prev, ai_profiles: next };
    });
  };

  const handleTestProfile = async (profile: AiProfile) => {
    setTestingId(profile.id);
    setTestResults((prev) => omitKey(prev, profile.id));
    try {
      const msg = await api.testAiConnection(profile);
      setTestResults((prev) => ({ ...prev, [profile.id]: { ok: true, text: msg } }));
    } catch (err) {
      setTestResults((prev) => ({ ...prev, [profile.id]: { ok: false, text: formatError(err) } }));
    } finally {
      setTestingId(null);
    }
  };

  const handleSave = async () => {
    try {
      await api.saveSettings(form);
      setDirty(false);
      onSaved(form);
      onNotify("Đã lưu cấu hình AI");
    } catch (err) {
      onNotify(`Lỗi lưu cấu hình AI: ${formatError(err)}`);
    }
  };

  return (
    <div className="settings-container stack-lg">
      <div className="ai-subnav-bar">
        <div className="filter-tabs">
          {AI_CONFIG_TAB_OPTIONS.map((tab) => (
            <button
              key={tab.key}
              type="button"
              className={`filter-tab ${activeTab === tab.key ? "active" : ""}`}
              onClick={() => setActiveTab(tab.key)}
            >
              {tab.label}
              {tab.key === AI_CONFIG_TAB.PROVIDERS && (
                <span className="filter-tab-count">
                  {readyProfileCount}/{form.ai_profiles.length}
                </span>
              )}
            </button>
          ))}
        </div>

        {dirty && <span className="tag tag-warn">Có thay đổi chưa lưu</span>}
      </div>

      {activeTab === AI_CONFIG_TAB.PROVIDERS ? (
        <div className="panel">
          <div className="panel-header">
            <div className="row-inline">
              <div className="panel-title">Danh sách nguồn AI & Thứ tự ưu tiên</div>
              <span className={`tag ${readyProfileCount > 0 ? "tag-success" : "tag-neutral"}`}>
                {readyProfileCount > 0
                  ? `${readyProfileCount}/${form.ai_profiles.length} nguồn sẵn sàng`
                  : "Chưa có nguồn sẵn sàng"}
              </span>
            </div>
            <div className="row-inline">
              <button className="btn btn-sm" type="button" onClick={() => setShowPicker(true)}>
                <Plus size={13} />
                Thêm nguồn AI
              </button>
              <button className="btn btn-primary btn-sm" onClick={handleSave} type="button">
                <Save size={13} />
                {dirty ? "Lưu cấu hình *" : "Lưu cấu hình"}
              </button>
            </div>
          </div>

          <div className="panel-body">
            <div className="ai-workspace">
              <div className="ai-master-col">
                <div className="ai-master-head">
                  <span className="preset-group-label">Thứ tự ưu tiên</span>
                  {form.ai_profiles.length > 1 && (
                    <label
                      className="checkbox-row text-xs"
                      title="Tự động chuyển sang nguồn tiếp theo bên dưới nếu nguồn trên gặp lỗi hoặc hết hạn mức"
                    >
                      <input
                        type="checkbox"
                        checked={form.ai_fallback_enabled}
                        onChange={(e) => patchForm({ ai_fallback_enabled: e.target.checked })}
                      />
                      Tự đổi khi lỗi
                      <HelpTip text="Tự chuyển sang nguồn bên dưới nếu nguồn đang dùng gặp lỗi hoặc hết hạn mức." />
                    </label>
                  )}
                </div>

                <div className="ai-master-list">
                  {form.ai_profiles.map((profile, idx) => {
                    const isSelected = selectedProfile?.id === profile.id;
                    const isCli = isCliProvider(profile.provider);
                    const detected = isCli ? cliMap[profile.provider] : undefined;
                    const readiness = getProfileReadiness(profile, detected);
                    return (
                      <div
                        key={profile.id}
                        className={`ai-master-item ${isSelected ? "ai-master-active" : ""} ${
                          profile.enabled ? "" : "ai-master-disabled"
                        }`}
                        onClick={() => setSelectedId(profile.id)}
                      >
                        <span
                          className={`mono rank-pill ${
                            idx === 0 && profile.enabled ? "rank-pill-primary" : ""
                          }`}
                        >
                          #{idx + 1}
                        </span>

                        <div className="ai-selector-info">
                          <div className="ai-selector-name truncate-text">
                            {profile.name || providerLabel(profile.provider)}
                          </div>
                          <div className="ai-master-status">
                            <span className={`status-dot status-dot-${readiness.tone}`} />
                            <span className="truncate-text">{readiness.label}</span>
                          </div>
                        </div>

                        {form.ai_profiles.length > 1 && (
                          <div
                            className="ai-master-arrows"
                            onClick={(e) => e.stopPropagation()}
                          >
                            <button
                              type="button"
                              className="btn btn-ghost btn-sm icon-only-btn"
                              disabled={idx === 0}
                              onClick={() => moveProfile(idx, -1)}
                              title="Đưa lên ưu tiên cao hơn"
                            >
                              <ArrowUp size={12} />
                            </button>
                            <button
                              type="button"
                              className="btn btn-ghost btn-sm icon-only-btn"
                              disabled={idx === form.ai_profiles.length - 1}
                              onClick={() => moveProfile(idx, 1)}
                              title="Đưa xuống ưu tiên thấp hơn"
                            >
                              <ArrowDown size={12} />
                            </button>
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>

                <button
                  type="button"
                  className="ai-add-dashed-btn"
                  onClick={() => setShowPicker(true)}
                >
                  <Plus size={13} />
                  Thêm nguồn AI mới
                </button>
              </div>

              <div className="ai-detail-col">
                {selectedProfile && (
                  <AiProfileCard
                    profile={selectedProfile}
                    rankIndex={selectedIndex}
                    canRemove={form.ai_profiles.length > 1}
                    testing={testingId === selectedProfile.id}
                    scanningClis={scanningClis}
                    testResult={testResults[selectedProfile.id]}
                    detectedCli={cliMap[selectedProfile.provider]}
                    onUpdate={(patch) => updateProfile(selectedProfile.id, patch)}
                    onTest={() => handleTestProfile(selectedProfile)}
                    onRemove={() => removeProfile(selectedProfile.id)}
                    onScanClis={refreshClis}
                  />
                )}
              </div>
            </div>
          </div>
        </div>
      ) : (
        <AiPromptsSection
          prompts={form.ai_prompts}
          dirty={dirty}
          onChange={patchPrompts}
          onResetAll={resetAllPrompts}
          onSave={handleSave}
        />
      )}

      <AiPresetPicker
        open={showPicker}
        cliMap={cliMap}
        scanningClis={scanningClis}
        onScanClis={refreshClis}
        onAddPreset={addPreset}
        onClose={() => setShowPicker(false)}
      />
    </div>
  );
}

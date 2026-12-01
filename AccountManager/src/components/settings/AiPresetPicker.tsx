import { useMemo, useState } from "react";
import { CheckCircle2, Cloud, HardDrive, Plus, RefreshCw, Terminal } from "lucide-react";
import {
  CLI_PRESETS,
  CLOUD_API_PRESETS,
  LOCAL_API_PRESETS,
  type PresetCategory,
  type PresetDef,
} from "../../constants/aiPresets";
import type { DetectedCli } from "../../types";
import { Modal } from "../ui/Modal";

interface AiPresetPickerProps {
  open: boolean;
  cliMap: Record<string, DetectedCli>;
  scanningClis: boolean;
  onScanClis: () => void;
  onAddPreset: (preset: PresetDef) => void;
  onClose: () => void;
}

export function AiPresetPicker({
  open,
  cliMap,
  scanningClis,
  onScanClis,
  onAddPreset,
  onClose,
}: AiPresetPickerProps) {
  const [tab, setTab] = useState<PresetCategory>("cloud");

  const readyCliCount = useMemo(
    () => CLI_PRESETS.filter((p) => p.cliDetectId && cliMap[p.cliDetectId]?.available).length,
    [cliMap]
  );

  const sortedCliPresets = useMemo(() => {
    return [...CLI_PRESETS].sort((a, b) => {
      const aReady = a.cliDetectId && cliMap[a.cliDetectId]?.available ? 1 : 0;
      const bReady = b.cliDetectId && cliMap[b.cliDetectId]?.available ? 1 : 0;
      if (aReady !== bReady) return bReady - aReady;
      if (a.key === "cli_custom") return 1;
      if (b.key === "cli_custom") return -1;
      return 0;
    });
  }, [cliMap]);

  const items: readonly PresetDef[] =
    tab === "cloud"
      ? CLOUD_API_PRESETS
      : tab === "cli"
      ? sortedCliPresets
      : LOCAL_API_PRESETS;

  return (
    <Modal open={open} title="Thêm nguồn AI mới" onClose={onClose}>
      <div className="stack-md">
        <div className="row-between flex-wrap">
          <div className="preset-tabs" role="tablist">
            <button
              type="button"
              role="tab"
              aria-selected={tab === "cloud"}
              className={`preset-tab ${tab === "cloud" ? "preset-tab-active" : ""}`}
              onClick={() => setTab("cloud")}
            >
              <Cloud size={13} />
              <span>Cloud API</span>
              <span className="preset-tab-count">{CLOUD_API_PRESETS.length}</span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "cli"}
              className={`preset-tab ${tab === "cli" ? "preset-tab-active" : ""}`}
              onClick={() => setTab("cli")}
            >
              <Terminal size={13} />
              <span>CLI trên máy</span>
              <span className={`preset-tab-count ${readyCliCount > 0 ? "preset-tab-count-ok" : ""}`}>
                {readyCliCount} sẵn sàng
              </span>
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "local"}
              className={`preset-tab ${tab === "local" ? "preset-tab-active" : ""}`}
              onClick={() => setTab("local")}
            >
              <HardDrive size={13} />
              <span>Local (Offline)</span>
            </button>
          </div>

          {tab === "cli" && (
            <button
              type="button"
              className="btn btn-sm"
              disabled={scanningClis}
              onClick={onScanClis}
              title="Quét lại các công cụ CLI đã cài trên máy"
            >
              <RefreshCw size={12} className={scanningClis ? "spin" : ""} />
              {scanningClis ? "Đang quét..." : "Quét lại CLI"}
            </button>
          )}
        </div>

        <div className="preset-grid">
          {items.map((preset) => {
            const detected = preset.cliDetectId ? cliMap[preset.cliDetectId] : undefined;
            const available = !!detected?.available;
            return (
              <button
                key={preset.key}
                type="button"
                className={`preset-card ${available ? "preset-card-ready" : ""}`}
                onClick={() => onAddPreset(preset)}
                title={
                  detected
                    ? available
                      ? `Đã cài đặt: ${detected.path}`
                      : `Chưa tìm thấy '${detected.command}' trên máy`
                    : preset.description
                }
              >
                <div className="preset-card-top">
                  <div className="row-inline-xs min-w-0">
                    {available ? (
                      <CheckCircle2 size={14} className="text-success shrink-0" />
                    ) : tab === "cli" ? (
                      <Terminal size={14} className="text-muted shrink-0" />
                    ) : tab === "local" ? (
                      <HardDrive size={14} className="text-muted shrink-0" />
                    ) : (
                      <Plus size={14} className="text-muted shrink-0" />
                    )}
                    <strong className="truncate-text">{preset.label}</strong>
                  </div>

                  {detected ? (
                    <span
                      className={`preset-badge ${
                        available ? "preset-badge-ok" : "preset-badge-missing"
                      }`}
                    >
                      {available ? "Đã cài" : "Chưa có"}
                    </span>
                  ) : (
                    preset.badge && <span className="preset-badge preset-badge-info">{preset.badge}</span>
                  )}
                </div>
                <div className="preset-card-desc">{preset.description}</div>
              </button>
            );
          })}
        </div>
      </div>
    </Modal>
  );
}

import { AlertTriangle, ShieldAlert, Sparkles } from "lucide-react";
import type { ScheduleWarning } from "../../types";
import { describeScheduleHuman } from "../../utils/schedule";

interface ScheduleWarningsBannerProps {
  warnings: ScheduleWarning[];
  prefixNote?: string;
  suggestedSchedule?: string | null;
  onApplySuggestion?: (nextSchedule: string) => void;
  compact?: boolean;
}

export function ScheduleWarningsBanner({
  warnings,
  prefixNote,
  suggestedSchedule,
  onApplySuggestion,
  compact = false,
}: ScheduleWarningsBannerProps) {
  if (warnings.length === 0) return null;

  const hasDanger = warnings.some((w) => w.severity === "danger");
  const hasOverlap = warnings.some((w) => w.code === "overlap");

  return (
    <div
      className={`schedule-warning-box ${hasDanger ? "alert-danger" : "alert-warn"} ${
        compact ? "schedule-warning-box-compact" : ""
      }`}
    >
      <div className="schedule-warning-header">
        <span className="row-inline-xs">
          {hasDanger ? <ShieldAlert size={14} /> : <AlertTriangle size={14} />}
          <b>
            {prefixNote ? `${prefixNote} ` : ""}
            {hasDanger
              ? "Cảnh báo rủi ro Checkpoint cao"
              : "Lưu ý lịch chạy & bảo vệ tài khoản"}
          </b>
        </span>

        {hasOverlap && suggestedSchedule && onApplySuggestion && (
          <button
            type="button"
            className="btn btn-xs"
            onClick={() => onApplySuggestion(suggestedSchedule)}
            title={`Đặt lại thành: ${describeScheduleHuman(suggestedSchedule)}`}
          >
            <Sparkles size={11} />
            Tự động lệch giờ tránh trùng
          </button>
        )}
      </div>

      <div className="schedule-warning-list">
        {warnings.map((w, idx) => (
          <div key={`${w.code}-${idx}`} className="schedule-warning-item">
            <div className="schedule-warning-title">• {w.title}</div>
            <div className="schedule-warning-detail">{w.detail}</div>
          </div>
        ))}
      </div>
    </div>
  );
}

import { useEffect, useMemo, useState } from "react";
import { Clock, Plus, Repeat, X } from "lucide-react";
import {
  SCHEDULE_FIXED_PRESETS,
  SCHEDULE_INTERVAL_PRESETS,
  SCHEDULE_LIMITS,
  SCHEDULE_WINDOW_PRESETS,
  WEEKDAY_OPTIONS,
  WEEKDAY_PRESETS,
} from "../../constants/defaults";
import { SCHEDULE_MODE, SCHEDULE_MODE_OPTIONS } from "../../constants/statusMaps";
import type { ScheduleMode } from "../../types";
import {
  describeScheduleHuman,
  detectScheduleMode,
  formatFixedSchedule,
  formatIntervalSchedule,
  formatNextRunLabel,
  getNextRunDates,
  normalizeLegacyCronToFriendly,
  normalizeWeekdays,
  parseFixedTimes,
  parseSchedule,
} from "../../utils/schedule";
import { HelpTip } from "../ui/HelpTip";

interface ScheduleTimesPickerProps {
  value: string;
  onChange: (next: string) => void;
}

export function ScheduleTimesPicker({ value, onChange }: ScheduleTimesPickerProps) {
  const friendlyValue = useMemo(() => normalizeLegacyCronToFriendly(value), [value]);
  const parsed = useMemo(() => parseSchedule(friendlyValue), [friendlyValue]);
  const detectedMode = detectScheduleMode(friendlyValue);

  const [activeMode, setActiveMode] = useState<ScheduleMode>(detectedMode);
  const [draftTime, setDraftTime] = useState<string>(SCHEDULE_LIMITS.DEFAULT_FIXED_TIME);

  const [intervalMinutes, setIntervalMinutes] = useState<number>(() =>
    parsed.mode === SCHEDULE_MODE.INTERVAL && parsed.everyMinutes
      ? parsed.everyMinutes
      : SCHEDULE_LIMITS.DEFAULT_INTERVAL_MINUTES
  );
  const [activeStart, setActiveStart] = useState<string>(() =>
    parsed.mode === SCHEDULE_MODE.INTERVAL && parsed.startTime
      ? parsed.startTime
      : SCHEDULE_LIMITS.DEFAULT_ACTIVE_START
  );
  const [activeEnd, setActiveEnd] = useState<string>(() =>
    parsed.mode === SCHEDULE_MODE.INTERVAL && parsed.endTime
      ? parsed.endTime
      : SCHEDULE_LIMITS.DEFAULT_ACTIVE_END
  );
  const [fixedTimesDraft, setFixedTimesDraft] = useState<string[]>(() =>
    detectedMode === SCHEDULE_MODE.FIXED ? parseFixedTimes(friendlyValue) : []
  );
  const [selectedDays, setSelectedDays] = useState<number[]>(() =>
    normalizeWeekdays(parsed.activeDaysOfWeek)
  );

  // Đồng bộ state nội bộ khi value đổi từ bên ngoài (mở modal hoặc bấm Tự động lệch giờ)
  useEffect(() => {
    const nextFriendly = normalizeLegacyCronToFriendly(value);
    const nextMode = detectScheduleMode(nextFriendly);
    const nextParsed = parseSchedule(nextFriendly);
    setActiveMode(nextMode);
    if (nextParsed.activeDaysOfWeek.length > 0) {
      setSelectedDays(normalizeWeekdays(nextParsed.activeDaysOfWeek));
    }
    if (nextMode === SCHEDULE_MODE.INTERVAL) {
      if (nextParsed.everyMinutes) setIntervalMinutes(nextParsed.everyMinutes);
      if (nextParsed.startTime) setActiveStart(nextParsed.startTime);
      if (nextParsed.endTime) setActiveEnd(nextParsed.endTime);
    } else {
      setFixedTimesDraft(parseFixedTimes(nextFriendly));
    }
  }, [value]);

  const commitInterval = (
    nextMins: number,
    nextStart: string,
    nextEnd: string,
    nextDays: number[] = selectedDays
  ) => {
    setIntervalMinutes(nextMins);
    setActiveStart(nextStart);
    setActiveEnd(nextEnd);
    setSelectedDays(nextDays);
    onChange(formatIntervalSchedule(nextMins, nextStart, nextEnd, nextDays));
  };

  const commitFixed = (nextList: string[], nextDays: number[] = selectedDays) => {
    const sorted = Array.from(new Set(nextList)).sort();
    setFixedTimesDraft(sorted);
    setSelectedDays(nextDays);
    onChange(formatFixedSchedule(sorted, nextDays));
  };

  const handleModeSwitch = (nextMode: ScheduleMode) => {
    if (nextMode === activeMode) return;
    setActiveMode(nextMode);

    if (nextMode === SCHEDULE_MODE.INTERVAL) {
      onChange(formatIntervalSchedule(intervalMinutes, activeStart, activeEnd, selectedDays));
    } else {
      const nextList =
        fixedTimesDraft.length > 0 ? fixedTimesDraft : [...SCHEDULE_FIXED_PRESETS[0].times];
      commitFixed(nextList, selectedDays);
    }
  };

  const handleAddFixed = () => {
    const added = parseFixedTimes(draftTime);
    if (added.length === 0) return;
    commitFixed([...fixedTimesDraft, added[0]]);
  };

  const handleRemoveFixed = (target: string) => {
    commitFixed(fixedTimesDraft.filter((t) => t !== target));
  };

  const commitDays = (nextDays: number[]) => {
    const normalized = normalizeWeekdays(nextDays);
    setSelectedDays(normalized);
    if (activeMode === SCHEDULE_MODE.INTERVAL) {
      onChange(formatIntervalSchedule(intervalMinutes, activeStart, activeEnd, normalized));
    } else {
      onChange(formatFixedSchedule(fixedTimesDraft, normalized));
    }
  };

  const toggleDay = (day: number) => {
    if (selectedDays.includes(day)) {
      if (selectedDays.length <= 1) return; // Giữ lại ít nhất 1 ngày
      commitDays(selectedDays.filter((d) => d !== day));
    } else {
      commitDays([...selectedDays, day]);
    }
  };

  const isPresetDays = (presetDays: number[]) =>
    presetDays.length === selectedDays.length &&
    presetDays.every((d) => selectedDays.includes(d));

  const nextRuns = useMemo(
    () =>
      parsed.valid
        ? getNextRunDates(friendlyValue, SCHEDULE_LIMITS.NEXT_RUNS_PREVIEW_COUNT)
        : [],
    [friendlyValue, parsed.valid]
  );

  return (
    <div className="schedule-picker">
      <div className="row-between flex-wrap">
        <label className="text-sm font-medium">
          Kiểu lịch chạy
          <HelpTip text="Chọn 'Lặp định kỳ' (mỗi 15 phút, 1 tiếng...) trong khung giờ mong muốn, hoặc chọn các mốc giờ cố định trong ngày." />
        </label>

        <div className="segmented-control schedule-mode-control">
          {SCHEDULE_MODE_OPTIONS.map((opt) => (
            <button
              key={opt.key}
              type="button"
              className={`segmented-btn ${activeMode === opt.key ? "active" : ""}`}
              onClick={() => handleModeSwitch(opt.key)}
            >
              {opt.key === SCHEDULE_MODE.INTERVAL ? <Repeat size={11} /> : <Clock size={11} />}
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      {/* Tab 1: Lặp định kỳ */}
      {activeMode === SCHEDULE_MODE.INTERVAL && (
        <div className="schedule-panel">
          <div className="schedule-subblock">
            <div className="text-xs text-muted">Tần suất lặp lại</div>
            <div className="schedule-presets">
              {SCHEDULE_INTERVAL_PRESETS.map((preset) => (
                <button
                  key={preset.minutes}
                  type="button"
                  className={`btn btn-xs ${
                    intervalMinutes === preset.minutes ? "btn-primary" : ""
                  }`}
                  onClick={() => commitInterval(preset.minutes, activeStart, activeEnd)}
                >
                  {preset.label}
                </button>
              ))}
              <div className="row-inline-xs">
                <span className="text-xs text-muted">Tùy chỉnh:</span>
                <input
                  className="input tabular w-72"
                  style={{ height: 26, padding: "2px 7px", fontSize: 12 }}
                  type="number"
                  min={SCHEDULE_LIMITS.INTERVAL_MIN_MINUTES}
                  max={SCHEDULE_LIMITS.INTERVAL_MAX_MINUTES}
                  value={intervalMinutes}
                  onChange={(e) => {
                    const raw = Number(e.target.value);
                    if (!Number.isFinite(raw)) return;
                    setIntervalMinutes(raw);
                    if (
                      raw >= SCHEDULE_LIMITS.INTERVAL_MIN_MINUTES &&
                      raw <= SCHEDULE_LIMITS.INTERVAL_MAX_MINUTES
                    ) {
                      onChange(
                        formatIntervalSchedule(raw, activeStart, activeEnd, selectedDays)
                      );
                    }
                  }}
                  onBlur={() => commitInterval(intervalMinutes, activeStart, activeEnd)}
                />
                <span className="text-xs text-muted">phút</span>
              </div>
            </div>
          </div>

          <div className="schedule-subblock">
            <div className="row-between flex-wrap">
              <span className="text-xs text-muted">Khung giờ hoạt động trong ngày</span>
              <div className="row-inline-xs flex-wrap">
                {SCHEDULE_WINDOW_PRESETS.map((w) => {
                  const active = activeStart === w.start && activeEnd === w.end;
                  return (
                    <button
                      key={w.label}
                      type="button"
                      className={`btn btn-xs ${active ? "btn-primary" : "btn-ghost"}`}
                      onClick={() => commitInterval(intervalMinutes, w.start, w.end)}
                    >
                      {w.label}
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="row-inline-sm flex-wrap">
              <span className="text-xs text-secondary">Từ</span>
              <input
                className="input tabular"
                style={{ width: 102 }}
                type="time"
                value={activeStart}
                onChange={(e) => commitInterval(intervalMinutes, e.target.value, activeEnd)}
              />
              <span className="text-xs text-secondary">đến</span>
              <input
                className="input tabular"
                style={{ width: 102 }}
                type="time"
                value={activeEnd}
                onChange={(e) => commitInterval(intervalMinutes, activeStart, e.target.value)}
              />
            </div>
          </div>
        </div>
      )}

      {/* Tab 2: Mốc giờ cố định */}
      {activeMode === SCHEDULE_MODE.FIXED && (
        <div className="schedule-panel">
          <div className="row-between flex-wrap">
            <div className="row-inline-sm flex-wrap">
              <input
                className="input tabular"
                style={{ width: 112 }}
                type="time"
                value={draftTime}
                onChange={(e) => setDraftTime(e.target.value)}
              />
              <button type="button" className="btn btn-sm" onClick={handleAddFixed}>
                <Plus size={13} />
                Thêm mốc
              </button>
            </div>

            <div className="row-inline-xs">
              {SCHEDULE_FIXED_PRESETS.map((preset) => (
                <button
                  key={preset.label}
                  type="button"
                  className="btn btn-xs btn-ghost"
                  title={`Đặt nhanh: ${preset.times.join(", ")}`}
                  onClick={() => commitFixed(preset.times)}
                >
                  {preset.label}
                </button>
              ))}
            </div>
          </div>

          {fixedTimesDraft.length === 0 ? (
            <span className="text-xs text-muted">Chưa có mốc giờ nào được chọn</span>
          ) : (
            <div className="row-inline-xs flex-wrap">
              {fixedTimesDraft.map((t) => (
                <span key={t} className="tag tag-accent tabular row-inline-xs">
                  {t}
                  <button
                    type="button"
                    className="author-chip-remove"
                    onClick={() => handleRemoveFixed(t)}
                    title={`Bỏ mốc ${t}`}
                  >
                    <X size={11} />
                  </button>
                </span>
              ))}
            </div>
          )}
        </div>
      )}

      {/* Chọn ngày chạy trong tuần (dùng chung cho cả 2 kiểu lịch) */}
      <div className="schedule-panel">
        <div className="row-between flex-wrap">
          <span className="text-xs text-muted">Ngày chạy trong tuần</span>
          <div className="row-inline-xs">
            {WEEKDAY_PRESETS.map((preset) => (
              <button
                key={preset.label}
                type="button"
                className={`btn btn-xs ${isPresetDays(preset.days) ? "btn-primary" : "btn-ghost"}`}
                onClick={() => commitDays(preset.days)}
              >
                {preset.label}
              </button>
            ))}
          </div>
        </div>

        <div className="weekday-row">
          {WEEKDAY_OPTIONS.map((opt) => {
            const active = selectedDays.includes(opt.day);
            return (
              <button
                key={opt.day}
                type="button"
                className={`weekday-pill ${active ? "active" : ""}`}
                onClick={() => toggleDay(opt.day)}
                aria-pressed={active}
              >
                {opt.label}
              </button>
            );
          })}
        </div>
      </div>

      {/* Xem trước lịch & các lượt sắp tới */}
      <div className="schedule-preview-card">
        <div className="text-xs text-secondary">{describeScheduleHuman(friendlyValue)}</div>
        {nextRuns.length > 0 && (
          <div className="row-inline-xs flex-wrap">
            <span className="text-xs text-muted">Sắp tới:</span>
            {nextRuns.map((dt) => (
              <span key={dt.getTime()} className="tag tag-neutral tabular">
                {formatNextRunLabel(dt)}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

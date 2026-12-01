import { useEffect, useState } from "react";
import { TASK_LIMITS } from "../../constants/defaults";
import {
  TIME_PRESETS,
  splitTimeWindow,
  toMinutes,
  type TimeUnit,
} from "../../utils/timeWindow";
import { CustomSelect } from "../ui/CustomSelect";
import { HelpTip } from "../ui/HelpTip";

interface TimeWindowPickerProps {
  minutes: number;
  onChange: (minutes: number) => void;
}

export function TimeWindowPicker({ minutes, onChange }: TimeWindowPickerProps) {
  const isPresetValue = TIME_PRESETS.some((p) => p.minutes === minutes);
  const [customMode, setCustomMode] = useState(!isPresetValue);
  const initialSplit = splitTimeWindow(minutes > 0 ? minutes : 60);
  const [customValue, setCustomValue] = useState(initialSplit.value);
  const [customUnit, setCustomUnit] = useState<TimeUnit>(initialSplit.unit);

  useEffect(() => {
    const isPreset = TIME_PRESETS.some((p) => p.minutes === minutes);
    setCustomMode(!isPreset);
    if (!isPreset) {
      const split = splitTimeWindow(minutes);
      setCustomValue(split.value);
      setCustomUnit(split.unit);
    }
  }, [minutes]);

  return (
    <div className="field full">
      <label>
        Tuổi bài viết cần quét
        <HelpTip text="Chỉ giữ bài đăng trong khoảng thời gian gần đây (VD: 2 giờ trước). Bài cũ hơn sẽ tự động bỏ qua." />
      </label>
      <div className="row-inline flex-wrap">
        <div className="flex-1 min-w-220">
          <CustomSelect
            value={customMode ? "custom" : String(minutes)}
            searchable={false}
            onChange={(val) => {
              if (val === "custom") {
                setCustomMode(true);
                onChange(toMinutes(customValue, customUnit));
              } else {
                setCustomMode(false);
                onChange(Number(val));
              }
            }}
            options={[
              ...TIME_PRESETS.map((p) => ({
                value: String(p.minutes),
                label: p.label,
              })),
              { value: "custom", label: "Tùy chỉnh khoảng thời gian..." },
            ]}
          />
        </div>

        {customMode && (
          <div className="row-inline-sm">
            <input
              className="input tabular w-88"
              type="number"
              min={TASK_LIMITS.TIME_WINDOW_VALUE_MIN}
              max={TASK_LIMITS.TIME_WINDOW_VALUE_MAX}
              value={customValue}
              onChange={(e) => {
                const v = Math.max(
                  TASK_LIMITS.TIME_WINDOW_VALUE_MIN,
                  Number(e.target.value) || TASK_LIMITS.TIME_WINDOW_VALUE_MIN
                );
                setCustomValue(v);
                onChange(toMinutes(v, customUnit));
              }}
            />
            <div className="w-120">
              <CustomSelect
                value={customUnit}
                searchable={false}
                onChange={(val) => {
                  const u = val as TimeUnit;
                  setCustomUnit(u);
                  onChange(toMinutes(customValue, u));
                }}
                options={[
                  { value: "minute", label: "phút trước" },
                  { value: "hour", label: "tiếng trước" },
                  { value: "day", label: "ngày trước" },
                ]}
              />
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

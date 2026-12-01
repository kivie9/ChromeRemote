import {
  SCHEDULE_LIMITS,
  SCHEDULE_PREFIXES,
  WEEKDAY_OPTIONS,
} from "../constants/defaults";
import { SCHEDULE_MODE } from "../constants/statusMaps";
import type {
  ScheduleMode,
  ScheduleWarning,
  Task,
  TaskMode,
  UpcomingTaskRun,
} from "../types";

export interface CronField {
  wildcard: boolean;
  values: Set<number>;
}

export interface CronExpr {
  raw: string;
  minute: CronField;
  hour: CronField;
  dom: CronField;
  month: CronField;
  dow: CronField;
}

export type InternalScheduleMode = ScheduleMode | "cron";

export interface ParsedSchedule {
  mode: InternalScheduleMode;
  valid: boolean;
  error?: string;
  times?: string[];
  everyMinutes?: number;
  startTime?: string;
  endTime?: string;
  cronExpr?: string;
  cron?: CronExpr;
  dailyMinutes: number[];
  activeDaysOfWeek: number[];
}

export interface ScheduleCandidate {
  id: number | null;
  account_id: number;
  schedule_time: string;
  schedule_enabled: boolean;
  mode: TaskMode;
  max_replies_per_day: number;
}

export interface AccountScheduleAlert {
  accountId: number;
  accountName: string;
  accountColor: string;
  enabledTaskCount: number;
  totalDailyRuns: number;
  warnings: ScheduleWarning[];
}

const MINUTES_PER_DAY = 1440;
const ALL_WEEKDAYS: readonly number[] = [0, 1, 2, 3, 4, 5, 6];
const DAY_SHORT_VI = ["CN", "T2", "T3", "T4", "T5", "T6", "T7"] as const;

export function formatMinutesAsHHMM(totalMinutes: number): string {
  const m = ((totalMinutes % MINUTES_PER_DAY) + MINUTES_PER_DAY) % MINUTES_PER_DAY;
  const hh = Math.floor(m / 60);
  const mm = m % 60;
  return `${String(hh).padStart(2, "0")}:${String(mm).padStart(2, "0")}`;
}

function parseHHMM(raw: string): { minutes: number; formatted: string } | null {
  const trimmed = raw.trim();
  if (!/^\d{1,2}:\d{2}$/.test(trimmed)) return null;
  const [hStr, mStr] = trimmed.split(":");
  const h = Number(hStr);
  const m = Number(mStr);
  if (!Number.isInteger(h) || !Number.isInteger(m) || h < 0 || h > 23 || m < 0 || m > 59) {
    return null;
  }
  return {
    minutes: h * 60 + m,
    formatted: `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}`,
  };
}

export function normalizeWeekdays(days?: number[]): number[] {
  if (!days || days.length === 0) return [...ALL_WEEKDAYS];
  const set = new Set<number>();
  for (const d of days) {
    if (Number.isInteger(d) && d >= 0 && d <= 7) {
      set.add(d === 7 ? 0 : d);
    }
  }
  if (set.size === 0) return [...ALL_WEEKDAYS];
  return Array.from(set).sort((a, b) => a - b);
}

function splitDaysSuffix(raw: string): { head: string; days: number[]; error?: string } {
  const hashIdx = raw.indexOf(SCHEDULE_PREFIXES.DAYS_SEP);
  if (hashIdx === -1) {
    return { head: raw, days: [...ALL_WEEKDAYS] };
  }
  const head = raw.slice(0, hashIdx).trim();
  const daysRaw = raw.slice(hashIdx + 1).trim();
  if (!daysRaw) {
    return {
      head,
      days: [],
      error: "Vui lòng chọn ít nhất 1 ngày trong tuần.",
    };
  }
  const set = new Set<number>();
  for (const part of daysRaw.split(",")) {
    const seg = part.trim();
    if (!/^\d+$/.test(seg)) {
      return {
        head,
        days: [],
        error: `Giá trị thứ '${seg}' không hợp lệ.`,
      };
    }
    const val = Number(seg);
    if (val < 0 || val > 7) {
      return {
        head,
        days: [],
        error: `Giá trị thứ '${seg}' phải nằm trong 0..7.`,
      };
    }
    set.add(val === 7 ? 0 : val);
  }
  return { head, days: Array.from(set).sort((a, b) => a - b) };
}

function formatDaysSuffix(days?: number[]): string {
  const normalized = normalizeWeekdays(days);
  if (normalized.length === ALL_WEEKDAYS.length) return "";
  return `${SCHEDULE_PREFIXES.DAYS_SEP}${normalized.join(",")}`;
}

export function formatDaysLabel(days: number[]): string {
  const set = new Set(normalizeWeekdays(days));
  if (set.size === 7) return "mỗi ngày";
  if (set.size === 5 && [1, 2, 3, 4, 5].every((d) => set.has(d))) return "T2–T6";
  if (set.size === 2 && set.has(0) && set.has(6)) return "Cuối tuần";
  return WEEKDAY_OPTIONS.filter((w) => set.has(w.day))
    .map((w) => w.label)
    .join(", ");
}

export function detectScheduleMode(raw: string): ScheduleMode {
  const trimmed = raw.trim();
  if (trimmed.startsWith(SCHEDULE_PREFIXES.EVERY)) {
    return SCHEDULE_MODE.INTERVAL;
  }
  if (trimmed.startsWith(SCHEDULE_PREFIXES.CRON)) {
    const parsed = parseSchedule(trimmed);
    if (parsed.valid && parsed.cron && parsed.dailyMinutes.length <= 6 && parsed.cron.minute.values.size === 1) {
      return SCHEDULE_MODE.FIXED;
    }
    return SCHEDULE_MODE.INTERVAL;
  }
  return SCHEDULE_MODE.FIXED;
}

export function parseFixedTimes(raw: string): string[] {
  const trimmed = raw.trim();
  if (
    trimmed.startsWith(SCHEDULE_PREFIXES.EVERY) ||
    trimmed.startsWith(SCHEDULE_PREFIXES.CRON)
  ) {
    return [];
  }
  const { head } = splitDaysSuffix(trimmed);
  const seen = new Set<string>();
  const out: string[] = [];
  for (const part of head.split(/[,;\s]+/)) {
    const parsed = parseHHMM(part);
    if (parsed && !seen.has(parsed.formatted)) {
      seen.add(parsed.formatted);
      out.push(parsed.formatted);
    }
  }
  return out.sort();
}

export function formatIntervalSchedule(
  everyMinutes: number,
  startHHMM: string,
  endHHMM: string,
  days?: number[]
): string {
  const clamped = Math.max(
    SCHEDULE_LIMITS.INTERVAL_MIN_MINUTES,
    Math.min(
      SCHEDULE_LIMITS.INTERVAL_MAX_MINUTES,
      Math.round(everyMinutes || SCHEDULE_LIMITS.DEFAULT_INTERVAL_MINUTES)
    )
  );
  const start = parseHHMM(startHHMM)?.formatted ?? SCHEDULE_LIMITS.DEFAULT_ACTIVE_START;
  const end = parseHHMM(endHHMM)?.formatted ?? SCHEDULE_LIMITS.DEFAULT_ACTIVE_END;
  return `${SCHEDULE_PREFIXES.EVERY}${clamped}@${start}-${end}${formatDaysSuffix(days)}`;
}

export function formatFixedSchedule(times: string[], days?: number[]): string {
  const sorted = Array.from(
    new Set(times.map((t) => parseHHMM(t)?.formatted).filter((v): v is string => Boolean(v)))
  ).sort();
  return `${sorted.join(", ")}${formatDaysSuffix(days)}`;
}

function computeIntervalDailyMinutes(
  everyMinutes: number,
  startMin: number,
  endMin: number
): number[] {
  const out: number[] = [];
  if (startMin <= endMin) {
    for (let m = startMin; m <= endMin; m += everyMinutes) {
      out.push(m);
    }
  } else {
    const span = endMin + MINUTES_PER_DAY - startMin;
    for (let dist = 0; dist <= span; dist += everyMinutes) {
      out.push((startMin + dist) % MINUTES_PER_DAY);
    }
    out.sort((a, b) => a - b);
  }
  return out;
}

function parseIntervalSchedule(body: string): ParsedSchedule {
  const daySplit = splitDaysSuffix(body.trim());
  if (daySplit.error) {
    return {
      mode: SCHEDULE_MODE.INTERVAL,
      valid: false,
      error: daySplit.error,
      dailyMinutes: [],
      activeDaysOfWeek: [],
    };
  }

  const trimmed = daySplit.head.trim();
  if (!trimmed) {
    return {
      mode: SCHEDULE_MODE.INTERVAL,
      valid: false,
      error: "Thiếu chu kỳ phút (ví dụ 30 phút từ 08:00 đến 22:00).",
      dailyMinutes: [],
      activeDaysOfWeek: daySplit.days,
    };
  }

  let minsStr = trimmed;
  let startHHMM: string = SCHEDULE_LIMITS.FULL_DAY_START;
  let endHHMM: string = SCHEDULE_LIMITS.FULL_DAY_END;
  let startMin = 0;
  let endMin = MINUTES_PER_DAY - 1;

  const atIdx = trimmed.indexOf("@");
  if (atIdx !== -1) {
    minsStr = trimmed.slice(0, atIdx).trim();
    const windowPart = trimmed.slice(atIdx + 1).trim();
    const dashIdx = windowPart.indexOf("-");
    if (dashIdx === -1) {
      return {
        mode: SCHEDULE_MODE.INTERVAL,
        valid: false,
        error: "Khung giờ hoạt động phải có dạng HH:MM-HH:MM (ví dụ 08:00-22:00).",
        dailyMinutes: [],
        activeDaysOfWeek: daySplit.days,
      };
    }
    const startParsed = parseHHMM(windowPart.slice(0, dashIdx));
    const endParsed = parseHHMM(windowPart.slice(dashIdx + 1));
    if (!startParsed || !endParsed) {
      return {
        mode: SCHEDULE_MODE.INTERVAL,
        valid: false,
        error: "Giờ bắt đầu/kết thúc không hợp lệ (cần định dạng HH:MM).",
        dailyMinutes: [],
        activeDaysOfWeek: daySplit.days,
      };
    }
    startHHMM = startParsed.formatted;
    endHHMM = endParsed.formatted;
    startMin = startParsed.minutes;
    endMin = endParsed.minutes;
  }

  if (!/^\d+$/.test(minsStr)) {
    return {
      mode: SCHEDULE_MODE.INTERVAL,
      valid: false,
      error: `Chu kỳ phút '${minsStr}' không hợp lệ.`,
      dailyMinutes: [],
      activeDaysOfWeek: daySplit.days,
    };
  }
  const everyMinutes = Number(minsStr);
  if (
    everyMinutes < SCHEDULE_LIMITS.INTERVAL_MIN_MINUTES ||
    everyMinutes > SCHEDULE_LIMITS.INTERVAL_MAX_MINUTES
  ) {
    return {
      mode: SCHEDULE_MODE.INTERVAL,
      valid: false,
      error: `Chu kỳ chạy định kỳ phải từ ${SCHEDULE_LIMITS.INTERVAL_MIN_MINUTES} đến ${SCHEDULE_LIMITS.INTERVAL_MAX_MINUTES} phút.`,
      everyMinutes,
      startTime: startHHMM,
      endTime: endHHMM,
      dailyMinutes: [],
      activeDaysOfWeek: daySplit.days,
    };
  }

  return {
    mode: SCHEDULE_MODE.INTERVAL,
    valid: true,
    everyMinutes,
    startTime: startHHMM,
    endTime: endHHMM,
    dailyMinutes: computeIntervalDailyMinutes(everyMinutes, startMin, endMin),
    activeDaysOfWeek: daySplit.days,
  };
}

function parseCronField(
  token: string,
  min: number,
  max: number,
  fieldName: string,
  normalizeSunday: boolean
): { field?: CronField; error?: string } {
  const raw = token.trim();
  if (!raw) {
    return { error: `Trường '${fieldName}' không được để trống.` };
  }
  const wildcard = raw === "*";
  const values = new Set<number>();

  for (const part of raw.split(",")) {
    const seg = part.trim();
    if (!seg) {
      return { error: `Trường '${fieldName}' có dấu phẩy thừa ('${raw}').` };
    }

    let rangePart = seg;
    let step = 1;
    const slashIdx = seg.indexOf("/");
    if (slashIdx !== -1) {
      rangePart = seg.slice(0, slashIdx).trim();
      const stepStr = seg.slice(slashIdx + 1).trim();
      if (!/^\d+$/.test(stepStr)) {
        return { error: `Bước nhảy '${stepStr}' trong '${fieldName}' không hợp lệ.` };
      }
      step = Number(stepStr);
      if (step <= 0) {
        return { error: `Bước nhảy trong '${fieldName}' phải lớn hơn 0.` };
      }
    }

    let start: number;
    let end: number;
    if (rangePart === "*") {
      start = min;
      end = max;
    } else if (rangePart.includes("-")) {
      const dashParts = rangePart.split("-");
      if (
        dashParts.length !== 2 ||
        !/^\d+$/.test(dashParts[0].trim()) ||
        !/^\d+$/.test(dashParts[1].trim())
      ) {
        return { error: `Khoảng '${rangePart}' trong '${fieldName}' không hợp lệ.` };
      }
      start = Number(dashParts[0].trim());
      end = Number(dashParts[1].trim());
      if (start < min || start > max || end < min || end > max || start > end) {
        return { error: `Khoảng ${start}-${end} trong '${fieldName}' không hợp lệ.` };
      }
    } else {
      if (!/^\d+$/.test(rangePart)) {
        return { error: `Giá trị '${rangePart}' trong '${fieldName}' không hợp lệ.` };
      }
      const single = Number(rangePart);
      if (single < min || single > max) {
        return { error: `Giá trị ${single} trong '${fieldName}' không hợp lệ.` };
      }
      start = single;
      end = slashIdx !== -1 ? max : single;
    }

    for (let cur = start; cur <= end; cur += step) {
      values.add(normalizeSunday && cur === 7 ? 0 : cur);
    }
  }

  return { field: { wildcard, values } };
}

function parseLegacyCronSchedule(body: string): ParsedSchedule {
  const expr = body.trim();
  const parts = expr ? expr.split(/\s+/) : [];
  if (parts.length !== 5) {
    return {
      mode: "cron",
      valid: false,
      cronExpr: expr,
      error: "Lịch chạy chưa hợp lệ.",
      dailyMinutes: [],
      activeDaysOfWeek: [],
    };
  }

  const mRes = parseCronField(parts[0], 0, 59, "phút", false);
  const hRes = parseCronField(parts[1], 0, 23, "giờ", false);
  const domRes = parseCronField(parts[2], 1, 31, "ngày", false);
  const monRes = parseCronField(parts[3], 1, 12, "tháng", false);
  const dowRes = parseCronField(parts[4], 0, 7, "thứ", true);

  const err = mRes.error || hRes.error || domRes.error || monRes.error || dowRes.error;
  if (err || !mRes.field || !hRes.field || !domRes.field || !monRes.field || !dowRes.field) {
    return {
      mode: "cron",
      valid: false,
      cronExpr: expr,
      error: err ?? "Lịch chạy chưa hợp lệ.",
      dailyMinutes: [],
      activeDaysOfWeek: [],
    };
  }

  const cron: CronExpr = {
    raw: expr,
    minute: mRes.field,
    hour: hRes.field,
    dom: domRes.field,
    month: monRes.field,
    dow: dowRes.field,
  };

  const hours = Array.from(cron.hour.values).sort((a, b) => a - b);
  const mins = Array.from(cron.minute.values).sort((a, b) => a - b);
  const dailyMinutes: number[] = [];
  for (const h of hours) {
    for (const m of mins) {
      dailyMinutes.push(h * 60 + m);
    }
  }

  const activeDaysOfWeek = cron.dom.wildcard
    ? Array.from(cron.dow.values).sort((a, b) => a - b)
    : [...ALL_WEEKDAYS];

  return {
    mode: "cron",
    valid: true,
    cronExpr: expr,
    cron,
    dailyMinutes,
    activeDaysOfWeek,
  };
}

export function parseSchedule(raw: string): ParsedSchedule {
  const trimmed = raw.trim();
  if (trimmed.startsWith(SCHEDULE_PREFIXES.EVERY)) {
    return parseIntervalSchedule(trimmed.slice(SCHEDULE_PREFIXES.EVERY.length));
  }
  if (trimmed.startsWith(SCHEDULE_PREFIXES.CRON)) {
    return parseLegacyCronSchedule(trimmed.slice(SCHEDULE_PREFIXES.CRON.length));
  }
  const daySplit = splitDaysSuffix(trimmed);
  if (daySplit.error) {
    return {
      mode: SCHEDULE_MODE.FIXED,
      valid: false,
      times: [],
      error: daySplit.error,
      dailyMinutes: [],
      activeDaysOfWeek: [],
    };
  }
  const times = parseFixedTimes(daySplit.head);
  if (times.length === 0) {
    return {
      mode: SCHEDULE_MODE.FIXED,
      valid: false,
      times: [],
      error: "Chưa có mốc giờ chạy hợp lệ (định dạng HH:MM).",
      dailyMinutes: [],
      activeDaysOfWeek: daySplit.days,
    };
  }
  return {
    mode: SCHEDULE_MODE.FIXED,
    valid: true,
    times,
    dailyMinutes: times.map((t) => parseHHMM(t)!.minutes),
    activeDaysOfWeek: daySplit.days,
  };
}

/** Chuyển dữ liệu cron cũ (nếu có trong DB) sang định dạng thân thiện Định kỳ / Mốc giờ khi mở form sửa. */
export function normalizeLegacyCronToFriendly(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed.startsWith(SCHEDULE_PREFIXES.CRON)) return raw;
  const parsed = parseSchedule(trimmed);
  if (!parsed.valid || parsed.dailyMinutes.length === 0) {
    return formatIntervalSchedule(
      SCHEDULE_LIMITS.DEFAULT_INTERVAL_MINUTES,
      SCHEDULE_LIMITS.DEFAULT_ACTIVE_START,
      SCHEDULE_LIMITS.DEFAULT_ACTIVE_END
    );
  }
  const days = parsed.activeDaysOfWeek;
  if (parsed.dailyMinutes.length <= 6 && parsed.cron && parsed.cron.minute.values.size === 1) {
    return formatFixedSchedule(parsed.dailyMinutes.map(formatMinutesAsHHMM), days);
  }
  const sorted = [...parsed.dailyMinutes].sort((a, b) => a - b);
  let step: number = SCHEDULE_LIMITS.DEFAULT_INTERVAL_MINUTES;
  if (sorted.length >= 2) {
    const diff = sorted[1] - sorted[0];
    if (
      diff >= SCHEDULE_LIMITS.INTERVAL_MIN_MINUTES &&
      diff <= SCHEDULE_LIMITS.INTERVAL_MAX_MINUTES
    ) {
      step = diff;
    }
  }
  return formatIntervalSchedule(
    step,
    formatMinutesAsHHMM(sorted[0]),
    formatMinutesAsHHMM(sorted[sorted.length - 1]),
    days
  );
}

function cronMatchesDay(cron: CronExpr, d: Date): boolean {
  const month = d.getMonth() + 1;
  if (!cron.month.values.has(month)) return false;
  const domMatch = cron.dom.values.has(d.getDate());
  const dowMatch = cron.dow.values.has(d.getDay());
  if (!cron.dom.wildcard && !cron.dow.wildcard) {
    return domMatch || dowMatch;
  }
  return domMatch && dowMatch;
}

export function getNextRunDates(
  raw: string,
  count: number = SCHEDULE_LIMITS.NEXT_RUNS_PREVIEW_COUNT,
  from: Date = new Date()
): Date[] {
  const parsed = parseSchedule(raw);
  if (!parsed.valid || parsed.dailyMinutes.length === 0) return [];

  const results: Date[] = [];
  const startBase = new Date(
    from.getFullYear(),
    from.getMonth(),
    from.getDate(),
    from.getHours(),
    from.getMinutes() + 1,
    0,
    0
  );
  const startMinDay0 = startBase.getHours() * 60 + startBase.getMinutes();

  for (let dayOffset = 0; dayOffset < 32 && results.length < count; dayOffset++) {
    const dayDate = new Date(
      startBase.getFullYear(),
      startBase.getMonth(),
      startBase.getDate() + dayOffset,
      0,
      0,
      0,
      0
    );
    if (parsed.cron) {
      if (!cronMatchesDay(parsed.cron, dayDate)) continue;
    } else if (!parsed.activeDaysOfWeek.includes(dayDate.getDay())) {
      continue;
    }
    for (const minOfDay of parsed.dailyMinutes) {
      if (dayOffset === 0 && minOfDay < startMinDay0) {
        continue;
      }
      results.push(
        new Date(
          dayDate.getFullYear(),
          dayDate.getMonth(),
          dayDate.getDate(),
          Math.floor(minOfDay / 60),
          minOfDay % 60,
          0,
          0
        )
      );
      if (results.length >= count) break;
    }
  }
  return results;
}

export function formatNextRunLabel(date: Date, now: Date = new Date()): string {
  const hm = formatMinutesAsHHMM(date.getHours() * 60 + date.getMinutes());
  const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const targetStart = new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
  const dayDiff = Math.round((targetStart - todayStart) / 86400000);
  if (dayDiff === 0) return `Hôm nay ${hm}`;
  if (dayDiff === 1) return `Ngày mai ${hm}`;
  return `${DAY_SHORT_VI[date.getDay()]} ${String(date.getDate()).padStart(2, "0")}/${String(
    date.getMonth() + 1
  ).padStart(2, "0")} ${hm}`;
}

export function getNextRunForTask(task: Task, from: Date = new Date()): Date | null {
  if (!task.schedule_enabled) return null;
  return getNextRunDates(task.schedule_time, 1, from)[0] ?? null;
}

export function formatCountdownLabel(target: Date, now: Date = new Date()): string {
  const diffMins = Math.max(0, Math.round((target.getTime() - now.getTime()) / 60000));
  if (diffMins < 1) return "Sắp chạy";
  if (diffMins < 60) return `sau ${diffMins} phút`;
  if (diffMins < MINUTES_PER_DAY) {
    const h = Math.floor(diffMins / 60);
    const m = diffMins % 60;
    return m === 0 ? `sau ${h} giờ` : `sau ${h}g ${m}p`;
  }
  const days = Math.floor(diffMins / MINUTES_PER_DAY);
  return `sau ${days} ngày`;
}

export function buildUpcomingTaskRuns(
  tasks: Task[],
  maxItems: number = SCHEDULE_LIMITS.UPCOMING_RUNS_MAX_ITEMS,
  now: Date = new Date()
): UpcomingTaskRun[] {
  const candidates: Array<{ task: Task; runAt: Date }> = [];
  for (const task of tasks) {
    if (!task.schedule_enabled) continue;
    const dates = getNextRunDates(task.schedule_time, maxItems, now);
    for (const runAt of dates) {
      candidates.push({ task, runAt });
    }
  }

  candidates.sort((a, b) => {
    const diff = a.runAt.getTime() - b.runAt.getTime();
    return diff !== 0 ? diff : a.task.id - b.task.id;
  });

  const sliced = candidates.slice(0, maxItems);
  const prevRunMsByAccount = new Map<number, number>();

  return sliced.map((item) => {
    const runMs = item.runAt.getTime();
    const prevMs = prevRunMsByAccount.get(item.task.account_id);
    const gapFromPrevSameAccountMins =
      prevMs !== undefined ? Math.round((runMs - prevMs) / 60000) : null;
    prevRunMsByAccount.set(item.task.account_id, runMs);
    return {
      task: item.task,
      runAt: item.runAt,
      gapFromPrevSameAccountMins,
      isCloseToPrevSameAccount:
        gapFromPrevSameAccountMins !== null &&
        gapFromPrevSameAccountMins < SCHEDULE_LIMITS.UPCOMING_CLOSE_GAP_MINUTES,
    };
  });
}

export function formatMinutesLabel(minutes: number): string {
  if (minutes >= 60 && minutes % 60 === 0) {
    return `${minutes / 60} tiếng`;
  }
  return `${minutes} phút`;
}

export function describeScheduleShort(raw: string, enabled: boolean): string {
  if (!enabled) return "Chạy tay";
  const parsed = parseSchedule(raw);
  if (!parsed.valid) return "Lịch không hợp lệ";
  const daySuffix =
    parsed.activeDaysOfWeek.length < 7 ? ` · ${formatDaysLabel(parsed.activeDaysOfWeek)}` : "";

  if (parsed.mode === SCHEDULE_MODE.INTERVAL && parsed.everyMinutes) {
    const isFullDay =
      parsed.startTime === SCHEDULE_LIMITS.FULL_DAY_START &&
      parsed.endTime === SCHEDULE_LIMITS.FULL_DAY_END;
    const base = isFullDay
      ? `Mỗi ${formatMinutesLabel(parsed.everyMinutes)} (24/7)`
      : `Mỗi ${formatMinutesLabel(parsed.everyMinutes)} (${parsed.startTime}–${parsed.endTime})`;
    return `${base}${daySuffix}`;
  }
  if (parsed.mode === "cron") {
    return `Lịch theo khung (${parsed.dailyMinutes.length} lượt/ngày)${daySuffix}`;
  }
  const times = parsed.times ?? [];
  if (times.length <= 1) {
    const prefix = parsed.activeDaysOfWeek.length === 7 ? "Mỗi ngày" : formatDaysLabel(parsed.activeDaysOfWeek);
    return `${prefix} ${times[0] ?? raw}`;
  }
  return `${times.length} lượt/ngày: ${times.slice(0, 2).join(", ")}${
    times.length > 2 ? ` +${times.length - 2}` : ""
  }${daySuffix}`;
}

export function describeScheduleHuman(raw: string): string {
  const parsed = parseSchedule(raw);
  if (!parsed.valid) return parsed.error ?? "Lịch chạy chưa hợp lệ";

  const count = parsed.dailyMinutes.length;
  const dayText = formatDaysLabel(parsed.activeDaysOfWeek);
  if (parsed.mode === SCHEDULE_MODE.INTERVAL && parsed.everyMinutes) {
    const isFullDay =
      parsed.startTime === SCHEDULE_LIMITS.FULL_DAY_START &&
      parsed.endTime === SCHEDULE_LIMITS.FULL_DAY_END;
    const windowText = isFullDay ? "cả ngày 24/7" : `từ ${parsed.startTime} đến ${parsed.endTime}`;
    return `Lặp mỗi ${formatMinutesLabel(parsed.everyMinutes)}, ${windowText}, ${dayText} (${count} lượt/ngày)`;
  }
  if (parsed.mode === "cron") {
    return `Lịch tự động cũ • ${count} lượt/ngày (${dayText})`;
  }
  return `Mốc giờ cố định (${count} lượt/ngày, ${dayText}): ${(parsed.times ?? []).join(", ")}`;
}

function circularMinuteDistance(a: number, b: number): number {
  const diff = Math.abs(a - b);
  return Math.min(diff, MINUTES_PER_DAY - diff);
}

function daysIntersect(a: ParsedSchedule, b: ParsedSchedule): boolean {
  return a.activeDaysOfWeek.some((d) => b.activeDaysOfWeek.includes(d));
}

interface CollisionDetail {
  otherTaskName: string;
  exactCount: number;
  nearCount: number;
  samples: string[];
}

function findCollisions(
  target: ParsedSchedule,
  others: Array<{ name: string; parsed: ParsedSchedule }>
): { totalHits: number; exactHits: number; details: CollisionDetail[] } {
  let totalHits = 0;
  let exactHits = 0;
  const details: CollisionDetail[] = [];

  for (const other of others) {
    if (!other.parsed.valid || !daysIntersect(target, other.parsed)) continue;
    let exactCount = 0;
    let nearCount = 0;
    const samples: string[] = [];

    for (const m1 of target.dailyMinutes) {
      let bestDist = Infinity;
      let bestOtherMin = -1;
      for (const m2 of other.parsed.dailyMinutes) {
        const d = circularMinuteDistance(m1, m2);
        if (d < bestDist) {
          bestDist = d;
          bestOtherMin = m2;
        }
        if (d === 0) break;
      }
      if (bestDist === 0) {
        exactCount += 1;
        if (samples.length < 4) samples.push(formatMinutesAsHHMM(m1));
      } else if (bestDist < SCHEDULE_LIMITS.CONFLICT_PROXIMITY_MINUTES) {
        nearCount += 1;
        if (samples.length < 4) {
          samples.push(`${formatMinutesAsHHMM(m1)} (~${formatMinutesAsHHMM(bestOtherMin)})`);
        }
      }
    }

    if (exactCount + nearCount > 0) {
      totalHits += exactCount + nearCount;
      exactHits += exactCount;
      details.push({
        otherTaskName: other.name,
        exactCount,
        nearCount,
        samples,
      });
    }
  }

  return { totalHits, exactHits, details };
}

export function analyzeTaskScheduleWarnings(
  candidate: ScheduleCandidate,
  allTasks: Task[],
  accountName?: string
): ScheduleWarning[] {
  const parsed = parseSchedule(candidate.schedule_time);
  if (!parsed.valid) return [];

  const warnings: ScheduleWarning[] = [];
  const accLabel = accountName ? `tài khoản "${accountName}"` : "cùng tài khoản";
  const sameAccountPeers = allTasks
    .filter(
      (t) =>
        t.id !== candidate.id &&
        t.account_id === candidate.account_id &&
        t.schedule_enabled
    )
    .map((t) => ({ name: t.name, parsed: parseSchedule(t.schedule_time) }))
    .filter((item) => item.parsed.valid);

  // 1. Trùng giờ hoặc sát giờ trên cùng profile
  const collisions = findCollisions(parsed, sameAccountPeers);
  if (collisions.totalHits > 0) {
    const names = collisions.details.map((d) => `"${d.otherTaskName}"`).join(", ");
    const allSamples = collisions.details.flatMap((d) => d.samples).slice(0, 4);
    const moreCount = Math.max(0, collisions.totalHits - allSamples.length);
    const kindText =
      collisions.exactHits > 0
        ? `trùng hoặc cách dưới ${SCHEDULE_LIMITS.CONFLICT_PROXIMITY_MINUTES} phút`
        : `cách nhau dưới ${SCHEDULE_LIMITS.CONFLICT_PROXIMITY_MINUTES} phút`;
    warnings.push({
      code: "overlap",
      severity: "warn",
      title: `Trùng / sát giờ với ${names} (${accLabel})`,
      detail: `Có ${collisions.totalHits} lượt ${kindText} (VD: ${allSamples.join(", ")}${
        moreCount > 0 ? ` +${moreCount}` : ""
      }). App sẽ xếp hàng chạy tuần tự nên không lỗi Chrome, nhưng mở liên tiếp trên 1 profile dễ bị Facebook nghi ngờ Checkpoint. Nên đặt lệch nhau ≥ ${SCHEDULE_LIMITS.CONFLICT_PROXIMITY_MINUTES}–10 phút.`,
    });
  }

  // 2. Tổng lượt chạy/ngày trên cùng 1 tài khoản
  const peerDailyRuns = sameAccountPeers.reduce(
    (sum, p) => sum + p.parsed.dailyMinutes.length,
    0
  );
  const totalAccountDailyRuns = peerDailyRuns + parsed.dailyMinutes.length;
  if (totalAccountDailyRuns >= SCHEDULE_LIMITS.HIGH_RISK_RUNS_PER_DAY_PER_ACCOUNT) {
    warnings.push({
      code: "high_frequency",
      severity: "danger",
      title: `Tần suất rất cao trên ${accLabel}: ${totalAccountDailyRuns} lượt/ngày`,
      detail: `Tổng lượt mở Chrome của ${accLabel} đang ở mức rất dày (${totalAccountDailyRuns} lượt/ngày, ngưỡng rủi ro ≥ ${SCHEDULE_LIMITS.HIGH_RISK_RUNS_PER_DAY_PER_ACCOUNT}). Nguy cơ dính Checkpoint hoặc hạn chế tính năng rất cao — nên giãn chu kỳ lên 30–60 phút hoặc thu hẹp khung giờ.`,
    });
  } else if (totalAccountDailyRuns >= SCHEDULE_LIMITS.WARN_RUNS_PER_DAY_PER_ACCOUNT) {
    warnings.push({
      code: "high_frequency",
      severity: "warn",
      title: `Tần suất dày trên ${accLabel}: ${totalAccountDailyRuns} lượt/ngày`,
      detail: `Tổng các nhiệm vụ dùng ${accLabel} chạy ${totalAccountDailyRuns} lượt/ngày (ngưỡng lưu ý ≥ ${SCHEDULE_LIMITS.WARN_RUNS_PER_DAY_PER_ACCOUNT}). Hãy cân nhắc giới hạn khung giờ hoạt động ban ngày.`,
    });
  }

  // 3. Chạy ban đêm (00:00 - 05:59)
  const nightSlots = parsed.dailyMinutes.filter(
    (m) =>
      m >= SCHEDULE_LIMITS.NIGHT_HOUR_START * 60 &&
      m < SCHEDULE_LIMITS.NIGHT_HOUR_END * 60
  );
  if (nightSlots.length > 0) {
    const sampleNight = nightSlots.slice(0, 3).map(formatMinutesAsHHMM).join(", ");
    warnings.push({
      code: "night_hours",
      severity: "warn",
      title: `Có ${nightSlots.length} lượt chạy ban đêm (00:00–06:00)`,
      detail: `Lịch có khung giờ đêm muộn/rạng sáng (${sampleNight}${
        nightSlots.length > 3 ? ", ..." : ""
      }). Nick hoạt động đều đặn xuyên đêm dễ bị Facebook đánh dấu bất thường — nên giới hạn khung giờ từ 08:00 đến 22:00.`,
    });
  }

  // 4. Tự động bình luận nhưng không giới hạn/ngày khi chạy nhiều lượt
  if (
    candidate.mode === "auto_reply" &&
    candidate.max_replies_per_day === 0 &&
    parsed.dailyMinutes.length >= 4
  ) {
    warnings.push({
      code: "unlimited_auto_reply",
      severity: "warn",
      title: "Tự động trả lời chưa đặt giới hạn bình luận/ngày",
      detail: `Nhiệm vụ đang bật tự trả lời với ${parsed.dailyMinutes.length} lượt/ngày nhưng 'Giới hạn bình luận / ngày' đang để 0 (không giới hạn). Nên đặt mức an toàn (VD: 5–15 bình luận/ngày).`,
    });
  }

  return warnings;
}

export function suggestStaggeredSchedule(
  candidate: ScheduleCandidate,
  allTasks: Task[]
): string | null {
  const parsed = parseSchedule(candidate.schedule_time);
  if (!parsed.valid || parsed.dailyMinutes.length === 0) return null;

  const peers = allTasks
    .filter(
      (t) =>
        t.id !== candidate.id &&
        t.account_id === candidate.account_id &&
        t.schedule_enabled
    )
    .map((t) => ({ name: t.name, parsed: parseSchedule(t.schedule_time) }))
    .filter((item) => item.parsed.valid);

  if (peers.length === 0) return null;

  const baseCollisions = findCollisions(parsed, peers).totalHits;
  if (baseCollisions === 0) return null;

  let bestSchedule: string | null = null;
  let bestHits = baseCollisions;

  const tryCandidate = (rawStr: string): boolean => {
    const p = parseSchedule(rawStr);
    if (!p.valid) return false;
    const hits = findCollisions(p, peers).totalHits;
    if (hits < bestHits) {
      bestHits = hits;
      bestSchedule = rawStr;
    }
    return hits === 0;
  };

  if (
    parsed.mode === SCHEDULE_MODE.INTERVAL &&
    parsed.everyMinutes &&
    parsed.startTime &&
    parsed.endTime
  ) {
    const startMin = parseHHMM(parsed.startTime)!.minutes;
    const endMin = parseHHMM(parsed.endTime)!.minutes;
    for (const offset of SCHEDULE_LIMITS.STAGGER_CANDIDATE_OFFSETS) {
      let nextStart: number;
      let nextEnd: number;
      if (startMin <= endMin && endMin + offset < MINUTES_PER_DAY) {
        nextStart = startMin + offset;
        nextEnd = endMin + offset;
      } else if (startMin - offset >= 0 && endMin - offset >= 0) {
        nextStart = startMin - offset;
        nextEnd = endMin - offset;
      } else if (startMin + offset < endMin) {
        nextStart = startMin + offset;
        nextEnd = endMin;
      } else {
        continue;
      }
      const nextRaw = formatIntervalSchedule(
        parsed.everyMinutes,
        formatMinutesAsHHMM(nextStart),
        formatMinutesAsHHMM(nextEnd),
        parsed.activeDaysOfWeek
      );
      if (tryCandidate(nextRaw)) return bestSchedule;
    }
    return bestSchedule;
  }

  if (parsed.mode === SCHEDULE_MODE.FIXED && parsed.times) {
    for (const offset of SCHEDULE_LIMITS.STAGGER_CANDIDATE_OFFSETS) {
      const nextTimes = parsed.times.map((t) => {
        const m = parseHHMM(t)!.minutes;
        const singleParsed: ParsedSchedule = {
          mode: SCHEDULE_MODE.FIXED,
          valid: true,
          times: [t],
          dailyMinutes: [m],
          activeDaysOfWeek: parsed.activeDaysOfWeek,
        };
        if (findCollisions(singleParsed, peers).totalHits === 0) {
          return t;
        }
        const shifted = m + offset < MINUTES_PER_DAY ? m + offset : Math.max(0, m - offset);
        return formatMinutesAsHHMM(shifted);
      });
      const nextRaw = formatFixedSchedule(nextTimes, parsed.activeDaysOfWeek);
      if (tryCandidate(nextRaw)) return bestSchedule;
    }
    return bestSchedule;
  }

  return bestSchedule;
}

export function analyzeAllTasksScheduleSummary(tasks: Task[]): {
  warningsByTaskId: Record<number, ScheduleWarning[]>;
  accountAlerts: AccountScheduleAlert[];
} {
  const warningsByTaskId: Record<number, ScheduleWarning[]> = {};
  const byAccount = new Map<
    number,
    {
      accountName: string;
      accountColor: string;
      enabledTasks: Task[];
      totalDailyRuns: number;
      warnings: ScheduleWarning[];
      seenKeys: Set<string>;
    }
  >();

  for (const task of tasks) {
    if (!task.schedule_enabled) continue;
    const parsed = parseSchedule(task.schedule_time);
    const taskWarnings = analyzeTaskScheduleWarnings(task, tasks, task.account_name);
    if (taskWarnings.length > 0) {
      warningsByTaskId[task.id] = taskWarnings;
    }

    let bucket = byAccount.get(task.account_id);
    if (!bucket) {
      bucket = {
        accountName: task.account_name,
        accountColor: task.account_color,
        enabledTasks: [],
        totalDailyRuns: 0,
        warnings: [],
        seenKeys: new Set(),
      };
      byAccount.set(task.account_id, bucket);
    }
    bucket.enabledTasks.push(task);
    bucket.totalDailyRuns += parsed.valid ? parsed.dailyMinutes.length : 0;

    for (const w of taskWarnings) {
      const dedupKey = w.code === "high_frequency" ? `acc:${w.code}` : `${task.id}:${w.code}`;
      if (!bucket.seenKeys.has(dedupKey)) {
        bucket.seenKeys.add(dedupKey);
        bucket.warnings.push(
          w.code === "high_frequency"
            ? w
            : { ...w, title: `[${task.name}] ${w.title}` }
        );
      }
    }
  }

  const accountAlerts: AccountScheduleAlert[] = [];
  for (const [accountId, b] of byAccount.entries()) {
    if (b.warnings.length > 0) {
      accountAlerts.push({
        accountId,
        accountName: b.accountName,
        accountColor: b.accountColor,
        enabledTaskCount: b.enabledTasks.length,
        totalDailyRuns: b.totalDailyRuns,
        warnings: b.warnings,
      });
    }
  }

  return { warningsByTaskId, accountAlerts };
}

export type TimeUnit = "minute" | "hour" | "day";

export const TIME_PRESETS = [
  { minutes: 0, label: "Không giới hạn (theo số bài tối đa)" },
  { minutes: 60, label: "1 tiếng trước" },
  { minutes: 120, label: "2 tiếng trước" },
  { minutes: 360, label: "6 tiếng trước" },
  { minutes: 720, label: "12 tiếng trước" },
  { minutes: 1440, label: "1 ngày (24 tiếng) trước" },
  { minutes: 4320, label: "3 ngày trước" },
  { minutes: 7200, label: "5 ngày trước" },
  { minutes: 10080, label: "7 ngày trước" },
] as const;

export function formatTimeWindow(minutes: number): string {
  if (!minutes || minutes <= 0) return "";
  if (minutes % 1440 === 0) return `Trong ${minutes / 1440} ngày trước`;
  if (minutes % 60 === 0) return `Trong ${minutes / 60} tiếng trước`;
  return `Trong ${minutes} phút trước`;
}

export function splitTimeWindow(minutes: number): { value: number; unit: TimeUnit } {
  if (minutes > 0 && minutes % 1440 === 0) return { value: minutes / 1440, unit: "day" };
  if (minutes > 0 && minutes % 60 === 0) return { value: minutes / 60, unit: "hour" };
  return { value: Math.max(1, minutes || 1), unit: "minute" };
}

export function toMinutes(value: number, unit: TimeUnit): number {
  const v = Math.max(1, Math.floor(value || 1));
  if (unit === "day") return v * 1440;
  if (unit === "hour") return v * 60;
  return v;
}

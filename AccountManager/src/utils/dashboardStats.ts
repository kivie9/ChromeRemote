import { POST_DATE_RANGE } from "../constants/statusMaps";
import type { DashboardSummary, PostDateRange } from "../types";

export const EMPTY_DASHBOARD_SUMMARY: DashboardSummary = {
  total_scanned: 0,
  scanned_today: 0,
  evaluated: 0,
  matched: 0,
  match_rate: 0,
  replied: 0,
  replied_today: 0,
  pending: 0,
  failed: 0,
  new_posts: 0,
  total_pending_all: 0,
  daily: [],
  by_account: [],
  by_group: [],
};

export const DASHBOARD_DATE_OPTIONS: ReadonlyArray<{ key: PostDateRange; label: string }> = [
  { key: POST_DATE_RANGE.TODAY, label: "Hôm nay" },
  { key: POST_DATE_RANGE.LAST_7D, label: "7 ngày" },
  { key: POST_DATE_RANGE.LAST_30D, label: "30 ngày" },
  { key: POST_DATE_RANGE.ALL, label: "Tất cả" },
];

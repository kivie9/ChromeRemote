import type { NavKey } from "../types";

export type NavGroupKey = "monitor" | "operate" | "system";

export interface NavItemDef {
  key: NavKey;
  label: string;
  pageTitle: string;
  group: NavGroupKey;
}

export const NAV_GROUP_LABELS: Record<NavGroupKey, string> = {
  monitor: "Theo dõi",
  operate: "Vận hành",
  system: "Hệ thống",
};

export const NAV_GROUP_ORDER: ReadonlyArray<NavGroupKey> = ["monitor", "operate", "system"];

export const NAV_ITEMS: ReadonlyArray<NavItemDef> = [
  { key: "dashboard", label: "Tổng quan", pageTitle: "Tổng quan hoạt động", group: "monitor" },
  { key: "posts", label: "Bài viết đã quét", pageTitle: "Bài viết đã quét", group: "monitor" },
  { key: "logs", label: "Lịch sử hoạt động", pageTitle: "Lịch sử hoạt động", group: "monitor" },
  { key: "tasks", label: "Nhiệm vụ hàng ngày", pageTitle: "Nhiệm vụ hàng ngày", group: "operate" },
  { key: "rules", label: "Quy tắc & Prompt", pageTitle: "Quy tắc & Prompt mẫu", group: "operate" },
  { key: "accounts", label: "Tài khoản", pageTitle: "Quản lý tài khoản", group: "operate" },
  { key: "ai", label: "Cấu hình AI", pageTitle: "Cấu hình AI & Prompt hệ thống", group: "system" },
  { key: "settings", label: "Cài đặt", pageTitle: "Cài đặt", group: "system" },
];

export const NAV_TITLES: Record<NavKey, string> = NAV_ITEMS.reduce(
  (acc, item) => {
    acc[item.key] = item.pageTitle;
    return acc;
  },
  {} as Record<NavKey, string>
);

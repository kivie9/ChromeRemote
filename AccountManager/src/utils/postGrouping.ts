import {
  POST_DATE_RANGE,
  POST_GROUP_BY,
  POST_STATUS,
} from "../constants/statusMaps";
import type { PostDateRange, PostGroupBy, ScrapedPost } from "../types";

const MS_PER_DAY = 1000 * 60 * 60 * 24;

export interface PostGroupCounts {
  total: number;
  new: number;
  pending: number;
  replied: number;
  failed: number;
  ignored: number;
}

export interface PostGroup {
  key: string;
  title: string;
  subtitle: string;
  badgeText?: string;
  accountColor?: string;
  posts: ScrapedPost[];
  counts: PostGroupCounts;
}

export interface FilterOption {
  id: number;
  label: string;
  count: number;
}

export function formatShortUrl(url: string): string {
  if (!url) return "";
  try {
    const parsed = new URL(url);
    const path = parsed.pathname.replace(/\/+$/, "");
    return `${parsed.hostname.replace(/^www\./, "")}${path}`;
  } catch {
    return url;
  }
}

function pad2(n: number): string {
  return String(n).padStart(2, "0");
}

function toDateKey(d: Date): string {
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

function getTodayAndYesterdayKeys(now = new Date()): { todayKey: string; yesterdayKey: string } {
  const todayKey = toDateKey(now);
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  return { todayKey, yesterdayKey: toDateKey(yesterday) };
}

export function matchesDateRange(createdAt: string, range: PostDateRange): boolean {
  if (range === POST_DATE_RANGE.ALL) return true;
  const datePart = createdAt.slice(0, 10); // "YYYY-MM-DD"
  if (datePart.length < 10) return true;

  const now = new Date();
  const { todayKey, yesterdayKey } = getTodayAndYesterdayKeys(now);

  if (range === POST_DATE_RANGE.TODAY) return datePart === todayKey;
  if (range === POST_DATE_RANGE.YESTERDAY) return datePart === yesterdayKey;

  const parsed = new Date(`${datePart}T00:00:00`);
  if (Number.isNaN(parsed.getTime())) return true;
  const diffDays = (now.getTime() - parsed.getTime()) / MS_PER_DAY;
  if (range === POST_DATE_RANGE.LAST_7D) return diffDays <= 7;
  if (range === POST_DATE_RANGE.LAST_30D) return diffDays <= 30;
  return true;
}

export function formatScanTimestamp(raw: string): string {
  if (!raw) return "";
  const datePart = raw.slice(0, 10);
  const timePart = raw.slice(11, 16); // HH:MM
  if (datePart.length < 10) return raw;

  const { todayKey, yesterdayKey } = getTodayAndYesterdayKeys();

  if (datePart === todayKey) {
    return timePart ? `Hôm nay ${timePart}` : "Hôm nay";
  }
  if (datePart === yesterdayKey) {
    return timePart ? `Hôm qua ${timePart}` : "Hôm qua";
  }
  const [, month, day] = datePart.split("-");
  return timePart ? `${day}/${month} ${timePart}` : `${day}/${month}`;
}

export function countStatuses(posts: ScrapedPost[]): PostGroupCounts {
  const counts: PostGroupCounts = {
    total: posts.length,
    new: 0,
    pending: 0,
    replied: 0,
    failed: 0,
    ignored: 0,
  };
  for (const p of posts) {
    if (p.status === POST_STATUS.NEW) counts.new += 1;
    else if (p.status === POST_STATUS.PENDING_APPROVAL) counts.pending += 1;
    else if (p.status === POST_STATUS.REPLIED) counts.replied += 1;
    else if (p.status === POST_STATUS.FAILED) counts.failed += 1;
    else if (p.status === POST_STATUS.IGNORED) counts.ignored += 1;
  }
  return counts;
}

/** Gom nhóm và đếm số bài theo 1 khóa (task / rule / account) để dựng dropdown lọc. */
export function buildFilterOptions(
  posts: ScrapedPost[],
  seedItems: ReadonlyArray<{ id: number; label: string }>,
  extract: (post: ScrapedPost) => { id: number; label: string } | null
): FilterOption[] {
  const map = new Map<number, { label: string; count: number }>();
  for (const item of seedItems) {
    map.set(item.id, { label: item.label, count: 0 });
  }
  for (const p of posts) {
    const info = extract(p);
    if (!info) continue;
    const cur = map.get(info.id);
    if (cur) cur.count += 1;
    else map.set(info.id, { label: info.label, count: 1 });
  }
  return Array.from(map.entries())
    .map(([id, v]) => ({ id, ...v }))
    .sort((a, b) => b.count - a.count || a.label.localeCompare(b.label));
}

export function getPostPageLabel(post: ScrapedPost): string {
  if (post.source_title.trim()) return post.source_title.trim();
  if (post.task_name.trim()) return post.task_name.trim();
  return formatShortUrl(post.task_target_url) || `Nhiệm vụ #${post.task_id}`;
}

export function getEffectiveRuleId(post: ScrapedPost): number {
  return post.matched_rule_id ?? post.task_rule_id;
}

export function getEffectiveRuleName(post: ScrapedPost): string {
  if (post.matched_rule_name.trim()) return post.matched_rule_name.trim();
  if (post.task_rule_name.trim()) return post.task_rule_name.trim();
  return "Chưa gán quy tắc";
}

export function groupPosts(posts: ScrapedPost[], groupBy: PostGroupBy): PostGroup[] {
  if (groupBy === POST_GROUP_BY.NONE) return [];

  const map = new Map<string, PostGroup>();

  for (const post of posts) {
    let key: string;
    let title: string;
    let subtitle: string;
    let badgeText: string | undefined;
    let accountColor: string | undefined;

    if (groupBy === POST_GROUP_BY.BATCH) {
      const batch = post.scan_batch_id || post.created_at.slice(0, 16);
      key = `batch:${post.task_id}:${batch}`;
      const pageLabel = getPostPageLabel(post);
      title =
        post.source_title && post.source_title !== post.task_name
          ? `${post.task_name} — ${post.source_title}`
          : pageLabel;
      subtitle = `${post.account_name} • ${formatShortUrl(post.task_target_url)}${
        post.task_rule_name ? ` • Quy tắc: ${post.task_rule_name}` : ""
      }`;
      badgeText = `Đợt quét ${formatScanTimestamp(batch)}`;
      accountColor = post.account_color;
    } else if (groupBy === POST_GROUP_BY.TASK) {
      key = `task:${post.task_id}`;
      title =
        post.source_title && post.source_title !== post.task_name
          ? `${post.task_name} — ${post.source_title}`
          : getPostPageLabel(post);
      subtitle = `${post.account_name} • ${formatShortUrl(post.task_target_url)}`;
      badgeText = post.task_rule_name ? `Quy tắc: ${post.task_rule_name}` : undefined;
      accountColor = post.account_color;
    } else {
      const ruleId = getEffectiveRuleId(post);
      const ruleName = getEffectiveRuleName(post);
      key = `rule:${ruleId}`;
      title = ruleName;
      subtitle = post.matched_rule_id
        ? "Các bài viết khớp hoặc thuộc quy tắc này"
        : "Các bài viết thuộc nhiệm vụ gán quy tắc này";
      badgeText = `Quy tắc #${ruleId}`;
    }

    let group = map.get(key);
    if (!group) {
      group = {
        key,
        title,
        subtitle,
        badgeText,
        accountColor,
        posts: [],
        counts: { total: 0, new: 0, pending: 0, replied: 0, failed: 0, ignored: 0 },
      };
      map.set(key, group);
    }
    group.posts.push(post);
  }

  const groups = Array.from(map.values());
  for (const g of groups) {
    g.counts = countStatuses(g.posts);
  }
  return groups;
}

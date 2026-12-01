import { useMemo, useState } from "react";
import { STORAGE_KEYS } from "../constants/defaults";
import {
  POST_DATE_RANGE,
  POST_GROUP_BY,
  POST_STATUS,
  POST_VIEW_MODE,
  VALID_POST_GROUP_BYS,
  VALID_POST_VIEW_MODES,
} from "../constants/statusMaps";
import type {
  Account,
  PostDateRange,
  PostFilter,
  PostGroupBy,
  PostViewMode,
  Rule,
  ScrapedPost,
  Task,
} from "../types";
import {
  buildFilterOptions,
  countStatuses,
  getEffectiveRuleId,
  getPostPageLabel,
  groupPosts,
  matchesDateRange,
} from "../utils/postGrouping";
import { usePersistedState } from "./usePersistedState";

interface UsePostsFilterArgs {
  posts: ScrapedPost[];
  tasks: Task[];
  accounts: Account[];
  rules: Rule[];
  statusFilter: PostFilter;
}

export function usePostsFilter({
  posts,
  tasks,
  accounts,
  rules,
  statusFilter,
}: UsePostsFilterArgs) {
  const [searchQuery, setSearchQuery] = useState("");
  const [taskFilter, setTaskFilter] = useState<number | null>(null);
  const [ruleFilter, setRuleFilter] = useState<number | null>(null);
  const [accountFilter, setAccountFilter] = useState<number | null>(null);
  const [dateRange, setDateRange] = useState<PostDateRange>(POST_DATE_RANGE.ALL);
  const [groupBy, setGroupBy] = usePersistedState<PostGroupBy>(
    STORAGE_KEYS.POSTS_GROUP_BY,
    POST_GROUP_BY.BATCH,
    VALID_POST_GROUP_BYS
  );
  const [viewMode, setViewMode] = usePersistedState<PostViewMode>(
    STORAGE_KEYS.POSTS_VIEW_MODE,
    POST_VIEW_MODE.GRID,
    VALID_POST_VIEW_MODES
  );
  const [collapsedGroups, setCollapsedGroups] = useState<Record<string, boolean>>({});

  const handleGroupByChange = (next: PostGroupBy) => {
    setGroupBy(next);
    setCollapsedGroups({});
  };

  const taskOptions = useMemo(
    () =>
      buildFilterOptions(
        posts,
        tasks.map((t) => ({ id: t.id, label: t.name })),
        (p) => ({ id: p.task_id, label: getPostPageLabel(p) })
      ),
    [posts, tasks]
  );

  const ruleOptions = useMemo(
    () =>
      buildFilterOptions(
        posts,
        rules.map((r) => ({ id: r.id, label: r.name })),
        (p) => {
          const rid = getEffectiveRuleId(p);
          return rid > 0
            ? { id: rid, label: p.matched_rule_name || p.task_rule_name || `Quy tắc #${rid}` }
            : null;
        }
      ),
    [posts, rules]
  );

  const accountOptions = useMemo(
    () =>
      buildFilterOptions(
        posts,
        accounts.map((a) => ({ id: a.id, label: a.shortcut_name })),
        (p) => ({ id: p.account_id, label: p.account_name })
      ),
    [posts, accounts]
  );

  const hasActiveFilters =
    searchQuery.trim().length > 0 ||
    taskFilter !== null ||
    ruleFilter !== null ||
    accountFilter !== null ||
    dateRange !== POST_DATE_RANGE.ALL;

  // Bước 1: Lọc theo tất cả tiêu chí trừ trạng thái (để tab trạng thái luôn hiển thị đúng số đếm)
  const nonStatusFilteredPosts = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return posts.filter((p) => {
      if (taskFilter !== null && p.task_id !== taskFilter) return false;
      if (accountFilter !== null && p.account_id !== accountFilter) return false;
      if (ruleFilter !== null && getEffectiveRuleId(p) !== ruleFilter) return false;
      if (!matchesDateRange(p.created_at, dateRange)) return false;
      if (q) {
        const haystack = [
          p.content,
          p.author,
          p.post_url,
          p.source_title,
          p.task_name,
          p.task_target_url,
          p.account_name,
          p.matched_rule_name,
          p.task_rule_name,
          p.match_reason,
        ]
          .join(" ")
          .toLowerCase();
        if (!haystack.includes(q)) return false;
      }
      return true;
    });
  }, [posts, taskFilter, accountFilter, ruleFilter, dateRange, searchQuery]);

  const statusCounts = useMemo(
    () => countStatuses(nonStatusFilteredPosts),
    [nonStatusFilteredPosts]
  );

  const visiblePosts = useMemo(() => {
    if (statusFilter === "all") return nonStatusFilteredPosts;
    return nonStatusFilteredPosts.filter((p) => p.status === statusFilter);
  }, [nonStatusFilteredPosts, statusFilter]);

  const visibleNewIds = useMemo(
    () => visiblePosts.filter((p) => p.status === POST_STATUS.NEW).map((p) => p.id),
    [visiblePosts]
  );

  const groups = useMemo(() => groupPosts(visiblePosts, groupBy), [visiblePosts, groupBy]);

  const allCollapsed =
    groups.length > 0 && groups.every((g) => Boolean(collapsedGroups[g.key]));

  const toggleCollapseAll = () => {
    if (allCollapsed) {
      setCollapsedGroups({});
    } else {
      const next: Record<string, boolean> = {};
      for (const g of groups) {
        next[g.key] = true;
      }
      setCollapsedGroups(next);
    }
  };

  const toggleGroupCollapse = (key: string) => {
    setCollapsedGroups((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  const resetFilters = () => {
    setSearchQuery("");
    setTaskFilter(null);
    setRuleFilter(null);
    setAccountFilter(null);
    setDateRange(POST_DATE_RANGE.ALL);
  };

  return {
    searchQuery,
    setSearchQuery,
    taskFilter,
    setTaskFilter,
    ruleFilter,
    setRuleFilter,
    accountFilter,
    setAccountFilter,
    dateRange,
    setDateRange,
    groupBy,
    handleGroupByChange,
    viewMode,
    setViewMode,
    collapsedGroups,
    toggleGroupCollapse,
    allCollapsed,
    toggleCollapseAll,
    hasActiveFilters,
    resetFilters,
    taskOptions,
    ruleOptions,
    accountOptions,
    statusCounts,
    visiblePosts,
    visibleNewIds,
    groups,
  };
}

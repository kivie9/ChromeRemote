import { useState } from "react";
import {
  ChevronsDownUp,
  ChevronsUpDown,
  Layers,
  LayoutGrid,
  LayoutList,
  RotateCcw,
  Search,
  SlidersHorizontal,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import {
  POST_DATE_OPTIONS,
  POST_FILTER_TABS,
  POST_GROUP_OPTIONS,
  POST_STATUS,
} from "../../constants/statusMaps";
import type {
  PostDateRange,
  PostFilter,
  PostGroupBy,
  PostViewMode,
  Rule,
} from "../../types";
import type { FilterOption, PostGroupCounts } from "../../utils/postGrouping";
import { CustomSelect } from "../ui/CustomSelect";

export type { FilterOption };

interface PostsToolbarProps {
  filter: PostFilter;
  onFilterChange: (f: PostFilter) => void;
  statusCounts: PostGroupCounts;
  searchQuery: string;
  onSearchChange: (q: string) => void;
  taskFilter: number | null;
  onTaskFilterChange: (id: number | null) => void;
  taskOptions: FilterOption[];
  ruleFilter: number | null;
  onRuleFilterChange: (id: number | null) => void;
  ruleOptions: FilterOption[];
  accountFilter: number | null;
  onAccountFilterChange: (id: number | null) => void;
  accountOptions: FilterOption[];
  dateRange: PostDateRange;
  onDateRangeChange: (r: PostDateRange) => void;
  hasActiveFilters: boolean;
  onResetFilters: () => void;
  groupBy: PostGroupBy;
  onGroupByChange: (g: PostGroupBy) => void;
  viewMode: PostViewMode;
  onViewModeChange: (v: PostViewMode) => void;
  allCollapsed: boolean;
  onToggleCollapseAll: () => void;
  groupCount: number;
  visibleCount: number;
  totalCount: number;
  visibleNewCount: number;
  rules: Rule[];
  selectedRuleId: number | null;
  onSelectRuleId: (id: number | null) => void;
  evaluatingAll: boolean;
  onEvaluateAll: () => void;
  onRequestDeleteFiltered: () => void;
  onRequestClearAll: () => void;
}

const GROUP_OPTIONS = POST_GROUP_OPTIONS;
const DATE_OPTIONS = POST_DATE_OPTIONS;

function getTabCount(counts: PostGroupCounts, key: PostFilter): number {
  switch (key) {
    case "all":
      return counts.total;
    case POST_STATUS.NEW:
      return counts.new;
    case POST_STATUS.PENDING_APPROVAL:
      return counts.pending;
    case POST_STATUS.REPLIED:
      return counts.replied;
    case POST_STATUS.FAILED:
      return counts.failed;
    case POST_STATUS.IGNORED:
      return counts.ignored;
  }
}

export function PostsToolbar({
  filter,
  onFilterChange,
  statusCounts,
  searchQuery,
  onSearchChange,
  taskFilter,
  onTaskFilterChange,
  taskOptions,
  ruleFilter,
  onRuleFilterChange,
  ruleOptions,
  accountFilter,
  onAccountFilterChange,
  accountOptions,
  dateRange,
  onDateRangeChange,
  hasActiveFilters,
  onResetFilters,
  groupBy,
  onGroupByChange,
  viewMode,
  onViewModeChange,
  allCollapsed,
  onToggleCollapseAll,
  groupCount,
  visibleCount,
  totalCount,
  visibleNewCount,
  rules,
  selectedRuleId,
  onSelectRuleId,
  evaluatingAll,
  onEvaluateAll,
  onRequestDeleteFiltered,
  onRequestClearAll,
}: PostsToolbarProps) {
  const [showFilters, setShowFilters] = useState(false);

  const activeAdvancedCount =
    (taskFilter !== null ? 1 : 0) +
    (ruleFilter !== null ? 1 : 0) +
    (accountFilter !== null ? 1 : 0) +
    (dateRange !== "all" ? 1 : 0) +
    (selectedRuleId !== null ? 1 : 0);

  return (
    <div className="panel posts-toolbar">
      {/* Hàng 1: Tab trạng thái & hành động chính */}
      <div className="panel-header">
        <div className="filter-tabs">
          {POST_FILTER_TABS.map((t) => {
            const cnt = getTabCount(statusCounts, t.key);
            return (
              <button
                key={t.key}
                type="button"
                className={`filter-tab ${filter === t.key ? "active" : ""}`}
                onClick={() => onFilterChange(t.key)}
              >
                <span>{t.label}</span>
                <span className="filter-tab-count tabular">{cnt}</span>
              </button>
            );
          })}
        </div>

        <div className="row-inline flex-wrap">
          <button
            type="button"
            className="btn btn-sm btn-primary"
            onClick={onEvaluateAll}
            disabled={evaluatingAll || visibleNewCount === 0}
            title={
              hasActiveFilters
                ? `Chỉ kiểm tra AI ${visibleNewCount} bài mới đang khớp bộ lọc`
                : `Kiểm tra AI ${visibleNewCount} bài mới`
            }
          >
            <Sparkles size={13} />
            {evaluatingAll ? "AI đang chấm..." : `Kiểm tra AI (${visibleNewCount})`}
          </button>

          {hasActiveFilters || filter !== "all" ? (
            <button
              type="button"
              className="btn btn-sm"
              onClick={onRequestDeleteFiltered}
              disabled={visibleCount === 0}
              title="Chỉ xóa các bài viết đang hiển thị theo bộ lọc hiện tại"
            >
              <Trash2 size={13} />
              Xóa đang lọc ({visibleCount})
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-sm"
              onClick={onRequestClearAll}
              disabled={totalCount === 0}
            >
              <Trash2 size={13} />
              Xóa tất cả
            </button>
          )}
        </div>
      </div>

      {/* Hàng 2: Tìm kiếm + nút mở Bộ lọc nâng cao + chế độ xem */}
      <div className="posts-view-bar">
        <div className="row-inline flex-wrap flex-1" style={{ minWidth: 240 }}>
          <div className="search-input-wrap" style={{ flex: "1 1 220px", maxWidth: 340 }}>
            <Search size={14} className="search-input-icon" />
            <input
              type="text"
              className="input input-compact search-input"
              value={searchQuery}
              onChange={(e) => onSearchChange(e.target.value)}
              placeholder="Tìm nội dung, tác giả, nhóm..."
            />
            {searchQuery && (
              <button
                type="button"
                className="search-clear-btn"
                onClick={() => onSearchChange("")}
                title="Xóa từ khóa tìm kiếm"
              >
                <X size={13} />
              </button>
            )}
          </div>

          <button
            type="button"
            className={`btn btn-sm ${showFilters || activeAdvancedCount > 0 ? "btn-primary" : ""}`}
            onClick={() => setShowFilters((v) => !v)}
            title="Mở bộ lọc theo nhiệm vụ, tài khoản, quy tắc, thời gian và phân nhóm"
          >
            <SlidersHorizontal size={13} />
            Bộ lọc
            {activeAdvancedCount > 0 ? ` (${activeAdvancedCount})` : ""}
          </button>

          {hasActiveFilters && (
            <button
              type="button"
              className="btn btn-sm btn-ghost"
              onClick={onResetFilters}
              title="Đặt lại tất cả bộ lọc"
            >
              <RotateCcw size={12} />
              Xóa lọc
            </button>
          )}
        </div>

        <div className="row-inline flex-wrap">
          <span className="text-xs text-muted tabular">
            <b>{visibleCount}</b> / {totalCount} bài
            {groupBy !== "none" && groupCount > 0 ? ` • ${groupCount} nhóm` : ""}
          </span>

          <div className="segmented-control" title="Chế độ hiển thị danh sách">
            <button
              type="button"
              className={`segmented-btn row-inline-xs ${viewMode === "grid" ? "active" : ""}`}
              onClick={() => onViewModeChange("grid")}
              title="Hiển thị dạng lưới nhiều cột"
            >
              <LayoutGrid size={12} />
              Lưới
            </button>
            <button
              type="button"
              className={`segmented-btn row-inline-xs ${viewMode === "list" ? "active" : ""}`}
              onClick={() => onViewModeChange("list")}
              title="Hiển thị dạng danh sách 1 cột"
            >
              <LayoutList size={12} />
              Danh sách
            </button>
          </div>

          {groupBy !== "none" && groupCount > 1 && (
            <button
              type="button"
              className="btn btn-xs btn-ghost"
              onClick={onToggleCollapseAll}
            >
              {allCollapsed ? (
                <>
                  <ChevronsUpDown size={13} />
                  Mở tất cả
                </>
              ) : (
                <>
                  <ChevronsDownUp size={13} />
                  Thu gọn
                </>
              )}
            </button>
          )}
        </div>
      </div>

      {/* Khu vực Bộ lọc nâng cao (ẩn mặc định cho gọn mắt) */}
      {showFilters && (
        <div className="posts-filter-bar">
          <div style={{ minWidth: 185, flex: "1 1 185px" }}>
            <CustomSelect
              compact
              value={taskFilter === null ? "" : String(taskFilter)}
              onChange={(v) => onTaskFilterChange(v ? Number(v) : null)}
              searchPlaceholder="Tìm trang / nhiệm vụ..."
              options={[
                { value: "", label: "Tất cả trang / nhiệm vụ" },
                ...taskOptions.map((opt) => ({
                  value: String(opt.id),
                  label: opt.label,
                  meta: String(opt.count),
                })),
              ]}
            />
          </div>

          <div style={{ minWidth: 165, flex: "1 1 165px" }}>
            <CustomSelect
              compact
              value={ruleFilter === null ? "" : String(ruleFilter)}
              onChange={(v) => onRuleFilterChange(v ? Number(v) : null)}
              searchPlaceholder="Tìm quy tắc..."
              options={[
                { value: "", label: "Tất cả quy tắc" },
                ...ruleOptions.map((opt) => ({
                  value: String(opt.id),
                  label: opt.label,
                  meta: String(opt.count),
                })),
              ]}
            />
          </div>

          <div style={{ minWidth: 165, flex: "1 1 165px" }}>
            <CustomSelect
              compact
              value={accountFilter === null ? "" : String(accountFilter)}
              onChange={(v) => onAccountFilterChange(v ? Number(v) : null)}
              searchPlaceholder="Tìm tài khoản..."
              options={[
                { value: "", label: "Tất cả tài khoản" },
                ...accountOptions.map((opt) => ({
                  value: String(opt.id),
                  label: opt.label,
                  meta: String(opt.count),
                })),
              ]}
            />
          </div>

          <div style={{ minWidth: 140 }}>
            <CustomSelect
              compact
              searchable={false}
              value={dateRange}
              onChange={(v) => onDateRangeChange(v as PostDateRange)}
              options={DATE_OPTIONS.map((opt) => ({
                value: opt.key,
                label: opt.label,
              }))}
            />
          </div>

          <div style={{ minWidth: 185, flex: "1 1 185px" }}>
            <CustomSelect
              compact
              value={selectedRuleId === null ? "" : String(selectedRuleId)}
              onChange={(v) => onSelectRuleId(v ? Number(v) : null)}
              searchPlaceholder="Tìm quy tắc chấm AI..."
              options={[
                { value: "", label: "Chấm AI theo quy tắc nhiệm vụ" },
                ...rules.map((r) => ({
                  value: String(r.id),
                  label: `Chấm AI bằng: ${r.name}`,
                })),
              ]}
            />
          </div>

          <div className="row-inline-xs flex-wrap">
            <span className="text-xs text-muted row-inline-xs">
              <Layers size={12} />
              Gom:
            </span>
            <div className="segmented-control">
              {GROUP_OPTIONS.map((opt) => (
                <button
                  key={opt.key}
                  type="button"
                  className={`segmented-btn ${groupBy === opt.key ? "active" : ""}`}
                  onClick={() => onGroupByChange(opt.key)}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

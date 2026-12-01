import { ChevronDown, ChevronRight, RotateCcw, Send, Sparkles, Trash2 } from "lucide-react";
import type { PostViewMode } from "../../types";
import type { PostGroup } from "../../utils/postGrouping";

interface PostGroupSectionProps {
  group: PostGroup;
  viewMode: PostViewMode;
  collapsed: boolean;
  onToggleCollapse: () => void;
  evaluating: boolean;
  onEvaluateGroup: () => void;
  replyableCount: number;
  repliedRetryCount: number;
  replying: boolean;
  onReplyGroup: () => void;
  onRetryRepliedGroup: () => void;
  onRequestDeleteGroup: () => void;
  children: React.ReactNode;
}

export function PostGroupSection({
  group,
  viewMode,
  collapsed,
  onToggleCollapse,
  evaluating,
  onEvaluateGroup,
  replyableCount,
  repliedRetryCount,
  replying,
  onReplyGroup,
  onRetryRepliedGroup,
  onRequestDeleteGroup,
  children,
}: PostGroupSectionProps) {
  const { counts } = group;

  return (
    <section className="post-group">
      <div
        className={`post-group-header ${collapsed ? "post-group-header-collapsed" : ""}`}
        role="button"
        tabIndex={0}
        onClick={onToggleCollapse}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            onToggleCollapse();
          }
        }}
      >
        <div className="post-group-title-wrap">
          <span className="post-group-chevron">
            {collapsed ? <ChevronRight size={14} /> : <ChevronDown size={14} />}
          </span>

          {group.accountColor && (
            <span
              className="color-dot color-dot-sm"
              style={{ backgroundColor: group.accountColor }}
              title="Màu tài khoản"
            />
          )}

          <div className="post-group-inline-title">
            <span className="post-group-title truncate-text" title={group.title}>
              {group.title}
            </span>
            {group.badgeText && (
              <span className="tag tag-xs tag-neutral">{group.badgeText}</span>
            )}
            {group.subtitle && (
              <span className="post-group-subtitle truncate-text" title={group.subtitle}>
                {group.subtitle}
              </span>
            )}
          </div>
        </div>

        <div className="post-group-right" onClick={(e) => e.stopPropagation()}>
          <div className="row-inline-xs">
            <span className="tag tag-xs tag-neutral tabular">{counts.total} bài</span>
            {counts.new > 0 && (
              <span className="tag tag-xs tag-accent tabular">{counts.new} mới</span>
            )}
            {counts.pending > 0 && (
              <span className="tag tag-xs tag-warn tabular">{counts.pending} chờ</span>
            )}
            {counts.replied > 0 && (
              <span className="tag tag-xs tag-success tabular">{counts.replied} đã TL</span>
            )}
            {counts.failed > 0 && (
              <span className="tag tag-xs tag-danger tabular">{counts.failed} lỗi</span>
            )}
          </div>

          <div className="row-inline-xs">
            {counts.new > 0 && (
              <button
                type="button"
                className="btn btn-xs"
                onClick={onEvaluateGroup}
                disabled={evaluating || replying}
                title={`Kiểm tra AI ${counts.new} bài mới trong nhóm này`}
              >
                <Sparkles size={11} />
                {evaluating ? "Đang chấm..." : `Chấm AI (${counts.new})`}
              </button>
            )}
            {replyableCount > 0 && (
              <button
                type="button"
                className="btn btn-xs btn-primary"
                onClick={onReplyGroup}
                disabled={replying || evaluating}
                title={`Gửi bình luận cho toàn bộ ${replyableCount} bài đủ điều kiện trong nhóm này`}
              >
                <Send size={11} />
                {replying ? "Đang gửi..." : `Trả lời tất cả (${replyableCount})`}
              </button>
            )}
            {repliedRetryCount > 0 && (
              <button
                type="button"
                className="btn btn-xs"
                onClick={onRetryRepliedGroup}
                disabled={replying || evaluating}
                title={`Gửi bình luận lại cho toàn bộ ${repliedRetryCount} bài đã trả lời trong nhóm này (gửi theo từng nhiệm vụ)`}
              >
                <RotateCcw size={11} />
                {replying ? "Đang gửi..." : `Trả lời lại (${repliedRetryCount})`}
              </button>
            )}
            <button
              type="button"
              className="btn btn-xs btn-ghost"
              onClick={onRequestDeleteGroup}
              title="Xóa tất cả bài viết trong nhóm này"
            >
              <Trash2 size={12} />
            </button>
          </div>
        </div>
      </div>

      {!collapsed && (
        <div className={viewMode === "grid" ? "post-group-body-grid" : "post-group-body"}>
          {children}
        </div>
      )}
    </section>
  );
}

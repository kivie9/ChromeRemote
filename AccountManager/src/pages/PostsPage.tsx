import { useState } from "react";
import { PostCard } from "../components/posts/PostCard";
import { PostGroupSection } from "../components/posts/PostGroupSection";
import { PostsToolbar } from "../components/posts/PostsToolbar";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import {
  isPostReadyToReply,
  isPostRepliedReadyToRetry,
  POST_GROUP_BY,
  POST_STATUS,
  POST_VIEW_MODE,
} from "../constants/statusMaps";
import { usePostsFilter } from "../hooks/usePostsFilter";
import { api } from "../lib/api";
import type { Account, PostFilter, Rule, RunnerStatus, ScrapedPost, Task } from "../types";
import { formatError } from "../utils/error";
import { omitKey } from "../utils/object";

interface DeleteDialogState {
  title: string;
  message: string;
  confirmLabel: string;
  mode: "all" | "ids";
  ids?: number[];
}

interface RetryRepliedDialogState {
  groupKey: string;
  groupTitle: string;
  posts: ScrapedPost[];
  count: number;
}

interface Props {
  posts: ScrapedPost[];
  tasks: Task[];
  accounts: Account[];
  rules: Rule[];
  runnerStatus: RunnerStatus;
  filter: PostFilter;
  onFilterChange: (f: PostFilter) => void;
  hasMore: boolean;
  onLoadMore: () => void;
  onRefresh: () => void;
  onNotify: (msg: string) => void;
}

export function PostsPage({
  posts,
  tasks,
  accounts,
  rules,
  runnerStatus,
  filter,
  onFilterChange,
  hasMore,
  onLoadMore,
  onRefresh,
  onNotify,
}: Props) {
  const [drafts, setDrafts] = useState<Record<number, string>>({});
  const [sendingId, setSendingId] = useState<number | null>(null);
  const [evaluatingAll, setEvaluatingAll] = useState(false);
  const [evaluatingGroupKey, setEvaluatingGroupKey] = useState<string | null>(null);
  const [replyingGroupKey, setReplyingGroupKey] = useState<string | null>(null);
  const [evaluatingId, setEvaluatingId] = useState<number | null>(null);
  const [selectedRuleId, setSelectedRuleId] = useState<number | null>(null);
  const [deleteDialog, setDeleteDialog] = useState<DeleteDialogState | null>(null);
  const [retryDialog, setRetryDialog] = useState<RetryRepliedDialogState | null>(null);

  const pf = usePostsFilter({
    posts,
    tasks,
    accounts,
    rules,
    statusFilter: filter,
  });

  const runBatchEvaluation = async (postIds: number[] | null, groupKey?: string) => {
    if (groupKey) setEvaluatingGroupKey(groupKey);
    else setEvaluatingAll(true);
    try {
      const res = await api.evaluateNewPosts(selectedRuleId, postIds);
      if (res.evaluated === 0) {
        onNotify("Không có bài viết mới nào cần kiểm tra AI");
      } else {
        onNotify(
          `AI đã kiểm tra ${res.evaluated} bài: khớp ${res.matched}, bỏ qua ${res.ignored}${
            res.errors > 0 ? `, lỗi ${res.errors}` : ""
          }`
        );
      }
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi kiểm tra AI: ${formatError(err)}`);
    } finally {
      if (groupKey) setEvaluatingGroupKey(null);
      else setEvaluatingAll(false);
    }
  };

  const handleEvaluateAll = () => {
    const ids = pf.hasActiveFilters || filter !== "all" ? pf.visibleNewIds : null;
    runBatchEvaluation(ids);
  };

  const handleEvaluateOne = async (postId: number) => {
    setEvaluatingId(postId);
    try {
      const res = await api.evaluateSinglePost(postId, selectedRuleId);
      onNotify(res.matched ? `AI đánh giá KHỚP: ${res.reason}` : `Không khớp: ${res.reason}`);
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi đánh giá AI: ${formatError(err)}`);
    } finally {
      setEvaluatingId(null);
    }
  };

  const handleApprove = async (post: ScrapedPost) => {
    if (runnerStatus.is_running) {
      onNotify("Đang có phiên Chrome khác hoạt động. Hãy đợi xong hoặc bấm Dừng trên thanh trên.");
      return;
    }
    const text = (drafts[post.id] ?? post.reply_text).trim();
    if (!text) {
      onNotify("Vui lòng nhập nội dung trả lời trước khi gửi");
      return;
    }
    setSendingId(post.id);
    try {
      await api.approvePostReply(post.id, text, post.status === POST_STATUS.REPLIED);
      setDrafts((prev) => omitKey(prev, post.id));
      onNotify("Đã gửi bình luận thành công");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi gửi bình luận: ${formatError(err)}`);
    } finally {
      setSendingId(null);
    }
  };

  const handleReplyGroup = async (
    groupKey: string,
    groupPosts: ScrapedPost[],
    retryReplied = false
  ) => {
    if (runnerStatus.is_running) {
      onNotify("Đang có phiên Chrome khác hoạt động, hãy đợi xong hoặc bấm Dừng.");
      return;
    }
    const predicate = retryReplied ? isPostRepliedReadyToRetry : isPostReadyToReply;
    const byTask = new Map<number, number[]>();
    for (const p of groupPosts) {
      if (!predicate(p)) continue;
      const list = byTask.get(p.task_id) ?? [];
      list.push(p.id);
      byTask.set(p.task_id, list);
    }
    if (byTask.size === 0) {
      onNotify("Không có bài viết nào đủ điều kiện để gửi bình luận");
      return;
    }

    setReplyingGroupKey(groupKey);
    let total = 0;
    let sent = 0;
    let failed = 0;
    try {
      for (const [taskId, ids] of byTask.entries()) {
        const res = await api.replyTaskPosts(taskId, ids, retryReplied);
        total += res.total;
        sent += res.sent;
        failed += res.failed;
      }
      onNotify(
        `${retryReplied ? "Đã gửi lại bình luận" : "Đã gửi bình luận"}: thành công ${sent}/${total}${
          failed > 0 ? `, lỗi ${failed}` : ""
        }`
      );
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi gửi bình luận hàng loạt: ${formatError(err)}`);
    } finally {
      setReplyingGroupKey(null);
    }
  };

  const handleDismiss = async (id: number) => {
    try {
      await api.dismissPost(id);
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi: ${formatError(err)}`);
    }
  };

  const handleDeleteSingle = async (postId: number) => {
    try {
      await api.deletePost(postId);
      setDrafts((prev) => omitKey(prev, postId));
      onNotify("Đã xóa bài viết");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi xóa bài viết: ${formatError(err)}`);
    }
  };

  const handleOpenPostChrome = async (accountId: number, postUrl: string) => {
    try {
      await api.openAccountChrome(accountId, postUrl);
    } catch (err) {
      onNotify(`Không thể mở Chrome: ${formatError(err)}`);
    }
  };

  const handleConfirmDelete = async () => {
    if (!deleteDialog) return;
    const dialog = deleteDialog;
    setDeleteDialog(null);
    try {
      if (dialog.mode === "all") {
        await api.clearPosts();
        setDrafts({});
        onNotify("Đã xóa toàn bộ lịch sử bài viết đã quét");
      } else if (dialog.ids && dialog.ids.length > 0) {
        const deleted = await api.deletePosts(dialog.ids);
        onNotify(`Đã xóa ${deleted} bài viết`);
      }
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi xóa: ${formatError(err)}`);
    }
  };

  const renderPostCard = (p: ScrapedPost) => (
    <PostCard
      key={p.id}
      post={p}
      viewMode={pf.viewMode}
      groupBy={pf.groupBy}
      draft={drafts[p.id] ?? p.reply_text}
      onDraftChange={(val) => setDrafts((prev) => ({ ...prev, [p.id]: val }))}
      evaluating={evaluatingId === p.id}
      sending={sendingId === p.id}
      onEvaluate={() => handleEvaluateOne(p.id)}
      onOpenChrome={() => handleOpenPostChrome(p.account_id, p.post_url)}
      onApprove={() => handleApprove(p)}
      onDismiss={() => handleDismiss(p.id)}
      onDelete={() => handleDeleteSingle(p.id)}
    />
  );

  return (
    <div className="posts-page">
      <PostsToolbar
        filter={filter}
        onFilterChange={onFilterChange}
        statusCounts={pf.statusCounts}
        searchQuery={pf.searchQuery}
        onSearchChange={pf.setSearchQuery}
        taskFilter={pf.taskFilter}
        onTaskFilterChange={pf.setTaskFilter}
        taskOptions={pf.taskOptions}
        ruleFilter={pf.ruleFilter}
        onRuleFilterChange={pf.setRuleFilter}
        ruleOptions={pf.ruleOptions}
        accountFilter={pf.accountFilter}
        onAccountFilterChange={pf.setAccountFilter}
        accountOptions={pf.accountOptions}
        dateRange={pf.dateRange}
        onDateRangeChange={pf.setDateRange}
        hasActiveFilters={pf.hasActiveFilters}
        onResetFilters={pf.resetFilters}
        groupBy={pf.groupBy}
        onGroupByChange={pf.handleGroupByChange}
        viewMode={pf.viewMode}
        onViewModeChange={pf.setViewMode}
        allCollapsed={pf.allCollapsed}
        onToggleCollapseAll={pf.toggleCollapseAll}
        groupCount={pf.groups.length}
        visibleCount={pf.visiblePosts.length}
        totalCount={posts.length}
        visibleNewCount={pf.visibleNewIds.length}
        rules={rules}
        selectedRuleId={selectedRuleId}
        onSelectRuleId={setSelectedRuleId}
        evaluatingAll={evaluatingAll}
        onEvaluateAll={handleEvaluateAll}
        onRequestDeleteFiltered={() =>
          setDeleteDialog({
            title: `Xóa ${pf.visiblePosts.length} bài viết đang lọc?`,
            message:
              "Chỉ các bài viết đang hiển thị theo bộ lọc hiện tại sẽ bị xóa khỏi cơ sở dữ liệu cục bộ. Hành động này không thể hoàn tác.",
            confirmLabel: `Xóa ${pf.visiblePosts.length} bài`,
            mode: "ids",
            ids: pf.visiblePosts.map((p) => p.id),
          })
        }
        onRequestClearAll={() =>
          setDeleteDialog({
            title: "Xóa toàn bộ lịch sử bài viết?",
            message:
              "Tất cả bài viết đã quét sẽ bị xóa khỏi cơ sở dữ liệu cục bộ. Hành động này không thể hoàn tác.",
            confirmLabel: "Xóa tất cả",
            mode: "all",
          })
        }
      />

      {pf.visiblePosts.length === 0 ? (
        <div className="panel">
          <div className="empty-state">
            {posts.length === 0 ? (
              <>
                Chưa có bài viết nào. Hãy chạy 1 nhiệm vụ ở tab <b>Nhiệm vụ hàng ngày</b> để quét
                bài viết về máy, sau đó bấm <b>Kiểm tra AI</b>.
              </>
            ) : (
              <>
                Không tìm thấy bài viết nào khớp với bộ lọc hiện tại.{" "}
                {pf.hasActiveFilters && (
                  <button
                    type="button"
                    className="btn btn-sm"
                    style={{ marginLeft: 8 }}
                    onClick={pf.resetFilters}
                  >
                    Xóa bộ lọc
                  </button>
                )}
              </>
            )}
          </div>
        </div>
      ) : pf.groupBy === POST_GROUP_BY.NONE ? (
        pf.viewMode === POST_VIEW_MODE.GRID ? (
          <div className="post-grid">{pf.visiblePosts.map(renderPostCard)}</div>
        ) : (
          <div className="panel post-list">{pf.visiblePosts.map(renderPostCard)}</div>
        )
      ) : (
        <div className="posts-groups-stack">
          {pf.groups.map((g) => {
            const groupNewIds = g.posts
              .filter((p) => p.status === POST_STATUS.NEW)
              .map((p) => p.id);
            const groupReplyableCount = g.posts.filter(isPostReadyToReply).length;
            const groupRepliedRetryCount = g.posts.filter(isPostRepliedReadyToRetry).length;
            return (
              <PostGroupSection
                key={g.key}
                group={g}
                viewMode={pf.viewMode}
                collapsed={Boolean(pf.collapsedGroups[g.key])}
                onToggleCollapse={() => pf.toggleGroupCollapse(g.key)}
                evaluating={evaluatingGroupKey === g.key || evaluatingAll}
                onEvaluateGroup={() => runBatchEvaluation(groupNewIds, g.key)}
                replyableCount={groupReplyableCount}
                repliedRetryCount={groupRepliedRetryCount}
                replying={replyingGroupKey === g.key}
                onReplyGroup={() => handleReplyGroup(g.key, g.posts, false)}
                onRetryRepliedGroup={() =>
                  setRetryDialog({
                    groupKey: g.key,
                    groupTitle: g.title,
                    posts: g.posts,
                    count: groupRepliedRetryCount,
                  })
                }
                onRequestDeleteGroup={() =>
                  setDeleteDialog({
                    title: `Xóa ${g.posts.length} bài trong nhóm này?`,
                    message: `Nhóm "${g.title}" (${g.posts.length} bài viết) sẽ bị xóa vĩnh viễn khỏi cơ sở dữ liệu cục bộ.`,
                    confirmLabel: `Xóa ${g.posts.length} bài`,
                    mode: "ids",
                    ids: g.posts.map((p) => p.id),
                  })
                }
              >
                {g.posts.map(renderPostCard)}
              </PostGroupSection>
            );
          })}
        </div>
      )}

      {hasMore && (
        <div className="row-inline" style={{ justifyContent: "center" }}>
          <button type="button" className="btn" onClick={onLoadMore}>
            Tải thêm bài viết cũ hơn
          </button>
        </div>
      )}

      <ConfirmDialog
        open={deleteDialog !== null}
        title={deleteDialog?.title ?? ""}
        message={deleteDialog?.message ?? ""}
        confirmLabel={deleteDialog?.confirmLabel ?? "Xóa"}
        onConfirm={handleConfirmDelete}
        onCancel={() => setDeleteDialog(null)}
      />

      <ConfirmDialog
        open={retryDialog !== null}
        title="Trả lời lại toàn bộ bài đã gửi?"
        message={
          retryDialog
            ? `Hệ thống sẽ gửi lại bình luận cho ${retryDialog.count} bài đã trả lời trong "${retryDialog.groupTitle}" theo từng nhiệm vụ.`
            : ""
        }
        confirmLabel={retryDialog ? `Gửi lại (${retryDialog.count})` : "Gửi lại"}
        onConfirm={() => {
          if (!retryDialog) return;
          const target = retryDialog;
          setRetryDialog(null);
          void handleReplyGroup(target.groupKey, target.posts, true);
        }}
        onCancel={() => setRetryDialog(null)}
      />
    </div>
  );
}

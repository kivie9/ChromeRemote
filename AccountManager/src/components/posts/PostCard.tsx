import { useState } from "react";
import {
  Check,
  ChevronDown,
  ChevronUp,
  Clock,
  ExternalLink,
  Globe,
  RotateCcw,
  Sparkles,
  Tag,
  Trash2,
  X,
} from "lucide-react";
import { DEFAULT_ACCOUNT_COLOR, POST_CARD_LIMITS } from "../../constants/defaults";
import {
  canReplyPost,
  POST_GROUP_BY,
  POST_STATUS,
  POST_STATUS_MAP,
  POST_VIEW_MODE,
} from "../../constants/statusMaps";
import type { PostGroupBy, PostViewMode, ScrapedPost } from "../../types";
import {
  formatScanTimestamp,
  formatShortUrl,
  getPostPageLabel,
} from "../../utils/postGrouping";

interface PostCardProps {
  post: ScrapedPost;
  viewMode: PostViewMode;
  groupBy: PostGroupBy;
  draft: string;
  onDraftChange: (value: string) => void;
  evaluating: boolean;
  sending: boolean;
  onEvaluate: () => void;
  onOpenChrome: () => void;
  onApprove: () => void;
  onDismiss: () => void;
  onDelete: () => void;
}

function PostReplyEditor({
  post,
  draft,
  onDraftChange,
  sending,
  forceOpen,
  onApprove,
  onDismiss,
  onCancelReplyAgain,
}: {
  post: ScrapedPost;
  draft: string;
  onDraftChange: (value: string) => void;
  sending: boolean;
  forceOpen: boolean;
  onApprove: () => void;
  onDismiss: () => void;
  onCancelReplyAgain: () => void;
}) {
  const isReplied = post.status === POST_STATUS.REPLIED;
  if (!canReplyPost(post.status) && !forceOpen) return null;
  const isRetry = post.status === POST_STATUS.FAILED || isReplied;
  return (
    <div className="post-reply-editor">
      <textarea
        className="textarea textarea-compact"
        rows={2}
        value={draft}
        onChange={(e) => onDraftChange(e.target.value)}
        placeholder="Nhập hoặc chỉnh sửa nội dung bình luận..."
      />
      <div className="row-inline-sm">
        <button
          type="button"
          className="btn btn-xs btn-primary"
          onClick={onApprove}
          disabled={sending}
        >
          {isRetry ? <RotateCcw size={12} /> : <Check size={12} />}
          {sending
            ? "Đang gửi..."
            : isReplied
              ? "Gửi lại"
              : isRetry
                ? "Thử gửi lại"
                : "Duyệt & Gửi"}
        </button>
        {isReplied ? (
          <button
            type="button"
            className="btn btn-xs"
            onClick={onCancelReplyAgain}
            disabled={sending}
          >
            <X size={12} />
            Hủy
          </button>
        ) : (
          <button type="button" className="btn btn-xs" onClick={onDismiss}>
            <X size={12} />
            Bỏ qua
          </button>
        )}
      </div>
    </div>
  );
}

function PostStatusNotices({
  post,
  expanded,
  compactLabel,
  replyingAgain,
  onStartReplyAgain,
}: {
  post: ScrapedPost;
  expanded: boolean;
  compactLabel: boolean;
  replyingAgain: boolean;
  onStartReplyAgain: () => void;
}) {
  const repliedPrefix = compactLabel ? "Đã TL" : "Đã trả lời";
  return (
    <>
      {post.error_message && (
        <div
          className={`post-inline-note text-danger ${expanded ? "" : "truncate-text"}`}
          title={post.error_message}
        >
          Lỗi: {post.error_message}
        </div>
      )}
      {post.status === POST_STATUS.REPLIED && (
        <div className="row-between">
          <div
            className={`post-replied-strip flex-1 ${expanded ? "" : "truncate-text"}`}
            title={
              post.reply_text
                ? `Đã trả lời (${post.replied_at}): "${post.reply_text}"`
                : `Đã trả lời (${post.replied_at})`
            }
          >
            {repliedPrefix} ({post.replied_at})
            {post.reply_text ? <>: &ldquo;{post.reply_text}&rdquo;</> : ""}
          </div>
          {!replyingAgain && (
            <button
              type="button"
              className="btn btn-xs shrink-0"
              onClick={onStartReplyAgain}
              title="Mở ô soạn để gửi bình luận lại cho bài viết này"
            >
              <RotateCcw size={11} />
              Trả lời lại
            </button>
          )}
        </div>
      )}
    </>
  );
}

function PostActionButtons({
  postUrl,
  expanded,
  showOpenLabel,
  onOpenChrome,
  onToggleExpand,
  onDelete,
  extraBefore,
}: {
  postUrl: string;
  expanded: boolean;
  showOpenLabel: boolean;
  onOpenChrome: () => void;
  onToggleExpand: () => void;
  onDelete: () => void;
  extraBefore?: React.ReactNode;
}) {
  return (
    <div className="post-row-actions">
      {extraBefore}
      {postUrl && (
        <button
          type="button"
          className="btn btn-xs btn-ghost"
          onClick={onOpenChrome}
          title={`Mở bài viết: ${postUrl}`}
        >
          <ExternalLink size={12} />
          {showOpenLabel && expanded ? "Mở bài" : ""}
        </button>
      )}
      <button
        type="button"
        className="btn btn-xs btn-ghost"
        onClick={onToggleExpand}
        title={expanded ? "Thu gọn" : "Xem chi tiết"}
      >
        {expanded ? <ChevronUp size={13} /> : <ChevronDown size={13} />}
      </button>
      <button
        type="button"
        className="btn btn-xs btn-ghost"
        onClick={onDelete}
        title="Xóa bài viết này"
      >
        <Trash2 size={12} />
      </button>
    </div>
  );
}

export function PostCard({
  post,
  viewMode,
  groupBy,
  draft,
  onDraftChange,
  evaluating,
  sending,
  onEvaluate,
  onOpenChrome,
  onApprove,
  onDismiss,
  onDelete,
}: PostCardProps) {
  const [expanded, setExpanded] = useState(false);
  const [replyingAgain, setReplyingAgain] = useState(false);
  const st = POST_STATUS_MAP[post.status] ?? POST_STATUS_MAP.new;
  const pageLabel = getPostPageLabel(post);
  const shortTargetUrl = formatShortUrl(post.task_target_url);
  const accountColor = post.account_color || DEFAULT_ACCOUNT_COLOR;

  const showSourceMeta = groupBy === POST_GROUP_BY.NONE || groupBy === POST_GROUP_BY.RULE;
  const showScanTime = groupBy !== POST_GROUP_BY.BATCH;
  const canEvaluate = post.status === POST_STATUS.NEW || post.status === POST_STATUS.IGNORED;
  const isLongContent =
    post.content.length > POST_CARD_LIMITS.TRUNCATE_CHAR_COUNT ||
    (post.content.match(/\n/g)?.length ?? 0) >= POST_CARD_LIMITS.TRUNCATE_NEWLINE_COUNT;

  const evaluateButton = canEvaluate ? (
    <button
      type="button"
      className="btn btn-xs shrink-0"
      onClick={onEvaluate}
      disabled={evaluating}
      title="Kiểm tra bài viết này bằng AI"
    >
      <Sparkles size={11} />
      {evaluating ? "Đang chấm..." : "Chấm AI"}
    </button>
  ) : null;

  const contentNode = expanded ? (
    <div
      className={
        viewMode === POST_VIEW_MODE.GRID ? "post-content post-content-grid-expanded" : "post-content"
      }
    >
      {post.content}
    </div>
  ) : (
    <div
      className={`${
        viewMode === POST_VIEW_MODE.GRID ? "post-tile-content" : "post-content-compact"
      } ${isLongContent ? "post-content-clickable" : ""}`}
      onClick={isLongContent ? () => setExpanded(true) : undefined}
      title={isLongContent ? "Bấm để xem toàn bộ nội dung" : undefined}
    >
      {post.content}
    </div>
  );

  if (viewMode === POST_VIEW_MODE.GRID) {
    return (
      <article className={`post-tile ${expanded ? "post-tile-expanded" : ""}`}>
        <div className="post-tile-head">
          <div className="post-tile-identity">
            <span className={`tag tag-xs ${st.cls}`}>{st.label}</span>
            <span className="post-row-author" title={post.author || "Không rõ tác giả"}>
              {post.author || "Không rõ tác giả"}
            </span>
          </div>

          <PostActionButtons
            postUrl={post.post_url}
            expanded={expanded}
            showOpenLabel={false}
            onOpenChrome={onOpenChrome}
            onToggleExpand={() => setExpanded((v) => !v)}
            onDelete={onDelete}
          />
        </div>

        {(post.post_time || showSourceMeta || post.matched_rule_name || showScanTime) && (
          <div className="post-tile-meta">
            {post.post_time && (
              <span className="post-meta-inline truncate-text" title={`Đăng lúc: ${post.post_time}`}>
                <Clock size={10} />
                <span className="truncate-text">{post.post_time}</span>
              </span>
            )}
            {showSourceMeta && (
              <span
                className="post-meta-inline truncate-text"
                title={`${post.account_name} • ${post.task_name}${
                  shortTargetUrl ? `\n${shortTargetUrl}` : ""
                }`}
              >
                <span className="color-dot color-dot-sm" style={{ backgroundColor: accountColor }} />
                <span className="truncate-text">{pageLabel}</span>
              </span>
            )}
            {post.matched_rule_name && (
              <span
                className="tag tag-xs tag-success"
                title={`Khớp quy tắc: ${post.matched_rule_name}`}
              >
                <Tag size={10} />
                {post.matched_rule_name}
              </span>
            )}
            {showScanTime && !post.post_time && (
              <span className="post-meta-inline" title={`Quét lúc: ${post.created_at}`}>
                Quét {formatScanTimestamp(post.created_at)}
              </span>
            )}
          </div>
        )}

        {expanded && (
          <div className="post-tile-details">
            <div className="post-meta-chips">
              <span className="meta-chip" title={`Tài khoản: ${post.account_name}`}>
                <span className="color-dot color-dot-sm" style={{ backgroundColor: accountColor }} />
                {post.account_name}
              </span>
              <span className="meta-chip" title={`Nhiệm vụ: ${post.task_name}`}>
                <Globe size={10} />
                <span className="truncate-text meta-chip-text">{pageLabel}</span>
              </span>
              <span className="text-xs text-muted">
                Quét {formatScanTimestamp(post.created_at)}
              </span>
            </div>
            {post.post_url && (
              <div className="url-truncate" title={post.post_url}>
                {post.post_url}
              </div>
            )}
          </div>
        )}

        {contentNode}

        <PostStatusNotices
          post={post}
          expanded={expanded}
          compactLabel={true}
          replyingAgain={replyingAgain}
          onStartReplyAgain={() => setReplyingAgain(true)}
        />

        <PostReplyEditor
          post={post}
          draft={draft}
          onDraftChange={onDraftChange}
          sending={sending}
          forceOpen={replyingAgain}
          onApprove={onApprove}
          onDismiss={onDismiss}
          onCancelReplyAgain={() => setReplyingAgain(false)}
        />

        {(post.match_reason || canEvaluate) && (
          <div className="post-tile-footer">
            <span
              className={`post-tile-reason ${expanded ? "" : "truncate-text"}`}
              title={post.match_reason || undefined}
            >
              {post.match_reason ? (
                <>
                  Đánh giá: <b>{post.match_reason}</b>
                </>
              ) : (
                ""
              )}
            </span>
            {evaluateButton}
          </div>
        )}
      </article>
    );
  }

  /* List mode */
  return (
    <article className={`post-row ${expanded ? "post-row-detailed" : ""}`}>
      <div className="post-row-head">
        <div className="post-row-identity">
          <span className={`tag tag-xs ${st.cls}`}>{st.label}</span>
          <span className="post-row-author" title={post.author || "Không rõ tác giả"}>
            {post.author || "Không rõ tác giả"}
          </span>

          {post.post_time && (
            <span className="post-meta-inline" title={`Thời gian đăng: ${post.post_time}`}>
              <Clock size={11} />
              {post.post_time}
            </span>
          )}

          {!expanded && (
            <>
              {showSourceMeta && (
                <>
                  <span className="post-meta-sep">·</span>
                  <span className="post-meta-inline" title={`Tài khoản: ${post.account_name}`}>
                    <span
                      className="color-dot color-dot-sm"
                      style={{ backgroundColor: accountColor }}
                    />
                    <span className="truncate-text" style={{ maxWidth: 110 }}>
                      {post.account_name}
                    </span>
                  </span>
                  <span className="post-meta-sep">·</span>
                  <span
                    className="post-meta-inline"
                    title={`Nhiệm vụ: ${post.task_name}${
                      shortTargetUrl ? `\nTrang: ${shortTargetUrl}` : ""
                    }`}
                  >
                    <Globe size={11} />
                    <span className="truncate-text" style={{ maxWidth: 160 }}>
                      {pageLabel}
                    </span>
                  </span>
                </>
              )}

              {post.matched_rule_name && (
                <span
                  className="tag tag-xs tag-success"
                  title={`Bài viết khớp với quy tắc: ${post.matched_rule_name}`}
                >
                  <Tag size={10} />
                  {post.matched_rule_name}
                </span>
              )}

              {showScanTime && (
                <span className="post-meta-inline" title={`Quét lúc: ${post.created_at}`}>
                  · {formatScanTimestamp(post.created_at)}
                </span>
              )}
            </>
          )}
        </div>

        <PostActionButtons
          postUrl={post.post_url}
          expanded={expanded}
          showOpenLabel={true}
          onOpenChrome={onOpenChrome}
          onToggleExpand={() => setExpanded((v) => !v)}
          onDelete={onDelete}
          extraBefore={evaluateButton}
        />
      </div>

      {expanded && (
        <>
          <div className="post-meta-chips">
            <span className="meta-chip" title={`Tài khoản: ${post.account_name}`}>
              <span className="color-dot" style={{ backgroundColor: accountColor }} />
              {post.account_name}
            </span>

            <span
              className="meta-chip"
              title={`Nhiệm vụ: ${post.task_name}${
                shortTargetUrl ? `\nTrang: ${shortTargetUrl}` : ""
              }`}
            >
              <Globe size={11} />
              <span className="truncate-text meta-chip-text">{pageLabel}</span>
            </span>

            {post.matched_rule_name ? (
              <span
                className="meta-chip meta-chip-matched"
                title={`Bài viết khớp với quy tắc: ${post.matched_rule_name}`}
              >
                <Tag size={11} />
                Khớp: {post.matched_rule_name}
              </span>
            ) : (
              post.task_rule_name && (
                <span
                  className="meta-chip"
                  title={`Quy tắc mặc định của nhiệm vụ: ${post.task_rule_name}`}
                >
                  <Tag size={11} />
                  {post.task_rule_name}
                </span>
              )
            )}

            <span className="text-xs text-muted" title={`Quét lúc: ${post.created_at}`}>
              Quét {formatScanTimestamp(post.created_at)}
            </span>
          </div>

          {post.post_url && (
            <div className="url-truncate" title={post.post_url}>
              {post.post_url}
            </div>
          )}
        </>
      )}

      {contentNode}

      {post.match_reason && (
        <div
          className={`post-inline-note text-secondary ${expanded ? "" : "truncate-text"}`}
          title={post.match_reason}
        >
          Đánh giá: <b>{post.match_reason}</b>
        </div>
      )}

      <PostStatusNotices
        post={post}
        expanded={expanded}
        compactLabel={false}
        replyingAgain={replyingAgain}
        onStartReplyAgain={() => setReplyingAgain(true)}
      />

      <PostReplyEditor
        post={post}
        draft={draft}
        onDraftChange={onDraftChange}
        sending={sending}
        forceOpen={replyingAgain}
        onApprove={onApprove}
        onDismiss={onDismiss}
        onCancelReplyAgain={() => setReplyingAgain(false)}
      />
    </article>
  );
}

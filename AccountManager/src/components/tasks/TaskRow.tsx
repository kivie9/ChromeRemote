import {
  AlertTriangle,
  CalendarClock,
  Clock,
  Globe,
  Pencil,
  Play,
  Send,
  SlidersHorizontal,
  ThumbsUp,
  Trash2,
  UserCheck,
  UserX,
  X,
} from "lucide-react";
import { TASK_MODE } from "../../constants/statusMaps";
import type { ScheduleWarning, Task } from "../../types";
import {
  describeScheduleHuman,
  describeScheduleShort,
  formatNextRunLabel,
  getNextRunForTask,
} from "../../utils/schedule";
import { formatTimeWindow } from "../../utils/timeWindow";

interface TaskRowProps {
  task: Task;
  isRunning: boolean;
  queuePosition: number | null;
  replyableCount: number;
  replying: boolean;
  warnings?: ScheduleWarning[];
  onRunNow: () => void;
  onRemoveFromQueue?: () => void;
  onReplyAll: () => void;
  onEdit: () => void;
  onRequestDelete: () => void;
}

export function TaskRow({
  task,
  isRunning,
  queuePosition,
  replyableCount,
  replying,
  warnings = [],
  onRunNow,
  onRemoveFromQueue,
  onReplyAll,
  onEdit,
  onRequestDelete,
}: TaskRowProps) {
  const scheduleLabel = describeScheduleShort(task.schedule_time, task.schedule_enabled);
  const scheduleTooltip = task.schedule_enabled
    ? describeScheduleHuman(task.schedule_time)
    : "Chưa bật lịch tự động";
  const nextRun = getNextRunForTask(task);

  const hasDangerWarning = warnings.some((w) => w.severity === "danger");
  const hasOverlapWarning = warnings.some((w) => w.code === "overlap");
  const warningBadgeLabel = hasDangerWarning
    ? "Rủi ro cao"
    : hasOverlapWarning
      ? "Trùng lịch"
      : "Lưu ý lịch";
  const warningTooltip = warnings.map((w) => `• ${w.title}: ${w.detail}`).join("\n");

  const isAutoReply = task.mode === TASK_MODE.AUTO_REPLY;

  return (
    <div className="task-row">
      {/* Hàng 1: Tên nhiệm vụ + 2 badge quan trọng nhất + nút thao tác */}
      <div className="task-row-top">
        <div className="task-row-title-group">
          <span className="task-row-name">{task.name}</span>
          <span
            className={`tag ${task.schedule_enabled ? "tag-success" : "tag-neutral"}`}
            title={scheduleTooltip}
          >
            <CalendarClock size={11} />
            {scheduleLabel}
          </span>
          {queuePosition !== null && (
            <span
              className="tag tag-accent"
              title={`Đang nằm ở vị trí thứ ${queuePosition} trong hàng đợi`}
            >
              Đang chờ (#{queuePosition})
            </span>
          )}
          {warnings.length > 0 && (
            <span
              className={`tag ${hasDangerWarning ? "tag-danger" : "tag-warn"}`}
              title={warningTooltip}
            >
              <AlertTriangle size={11} />
              {warningBadgeLabel}
            </span>
          )}
          <span
            className={`tag ${isAutoReply ? "tag-warn" : "tag-neutral"}`}
            title={
              isAutoReply
                ? "Quét & chấm AI khớp xong sẽ tự gửi bình luận luôn"
                : "Quét & chấm AI xong sẽ lưu vào Chờ duyệt để bạn kiểm tra trước"
            }
          >
            {isAutoReply ? "Tự trả lời sau quét" : "Chờ duyệt tay"}
          </span>
        </div>

        <div className="task-row-actions">
          {replyableCount > 0 && (
            <button
              type="button"
              className="btn btn-sm"
              onClick={onReplyAll}
              disabled={replying || isRunning}
              title={`Gửi bình luận cho toàn bộ ${replyableCount} bài viết đủ điều kiện của nhiệm vụ này`}
            >
              <Send size={12} />
              {replying ? "Đang gửi..." : `Trả lời tất cả (${replyableCount})`}
            </button>
          )}
          {queuePosition !== null && onRemoveFromQueue ? (
            <button
              type="button"
              className="btn btn-sm"
              onClick={onRemoveFromQueue}
              disabled={isRunning || replying}
              title="Bỏ nhiệm vụ này khỏi hàng đợi chờ lượt"
            >
              <X size={12} />
              Bỏ chờ (#{queuePosition})
            </button>
          ) : (
            <button
              type="button"
              className="btn btn-sm btn-primary"
              onClick={onRunNow}
              disabled={isRunning || replying}
            >
              <Play size={12} />
              {isRunning ? "Đang chạy..." : "Chạy ngay"}
            </button>
          )}
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={onEdit}
            title="Chỉnh sửa nhiệm vụ"
          >
            <Pencil size={13} />
          </button>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={onRequestDelete}
            title="Xóa nhiệm vụ"
          >
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      {/* Hàng 2: Nguồn quét (Tài khoản · Quy tắc · Link) */}
      <div className="task-row-meta">
        <span className="task-meta-item">
          <span className="color-dot" style={{ background: task.account_color }} />
          <b>{task.account_name}</b>
        </span>
        <span className="task-meta-item">
          <SlidersHorizontal size={12} />
          {task.rule_name}
        </span>
        <span className="task-meta-item task-meta-url">
          <Globe size={12} className="shrink-0" />
          <span className="url-truncate" title={task.target_url}>
            {task.target_url}
          </span>
        </span>
      </div>

      {/* Hàng 3: Tóm tắt cấu hình gọn nhẹ (không biến tất cả thành badge màu) */}
      <div className="row-inline flex-wrap text-xs text-muted">
        {nextRun && (
          <>
            <span className="text-secondary">
              Lượt tới: <b className="tabular">{formatNextRunLabel(nextRun)}</b>
            </span>
            <span>·</span>
          </>
        )}
        <span>Tối đa {task.max_posts} bài/phiên</span>
        {task.max_replies_per_day > 0 && (
          <>
            <span>·</span>
            <span>Giới hạn {task.max_replies_per_day} TL/ngày</span>
          </>
        )}
        {task.time_window_minutes > 0 && (
          <>
            <span>·</span>
            <span className="row-inline-xs">
              <Clock size={11} />
              Bài trong {formatTimeWindow(task.time_window_minutes)}
            </span>
          </>
        )}
        {task.like_before_comment && (
          <>
            <span>·</span>
            <span className="row-inline-xs">
              <ThumbsUp size={11} />
              Tự Like
            </span>
          </>
        )}
        <span>·</span>
        <span>{task.close_tab_after_run ? "Tự đóng tab" : "Giữ tab mở"}</span>
        {task.author_filter_mode !== "all" && task.author_filter_names.length > 0 && (
          <>
            <span>·</span>
            <span
              className={`row-inline-xs ${
                task.author_filter_mode === "include" ? "text-secondary" : "text-danger"
              }`}
              title={
                (task.author_filter_mode === "include"
                  ? "Chỉ lấy bài của: "
                  : "Loại trừ bài của: ") + task.author_filter_names.join(", ")
              }
            >
              {task.author_filter_mode === "include" ? (
                <UserCheck size={11} />
              ) : (
                <UserX size={11} />
              )}
              {task.author_filter_mode === "include" ? "Chỉ: " : "Loại trừ: "}
              {task.author_filter_names[0]}
              {task.author_filter_names.length > 1
                ? ` +${task.author_filter_names.length - 1}`
                : ""}
            </span>
          </>
        )}
      </div>

      {/* Hàng 4: Kết quả gần nhất */}
      <div className="task-row-status">
        <span>
          Kết quả gần nhất: <b className="text-secondary">{task.last_status}</b>
        </span>
        {task.last_run_at && <span className="tabular text-muted">{task.last_run_at}</span>}
      </div>
    </div>
  );
}

import { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  ArrowRight,
  CalendarClock,
  ListOrdered,
  Play,
  Square,
  X,
} from "lucide-react";
import { SCHEDULE_LIMITS } from "../../constants/defaults";
import type { RunnerStatus, Task } from "../../types";
import {
  buildUpcomingTaskRuns,
  formatCountdownLabel,
  formatNextRunLabel,
} from "../../utils/schedule";

interface TaskQueuePanelProps {
  tasks: Task[];
  runnerStatus: RunnerStatus;
  onStopRunning: () => void;
  onRemoveQueued: (taskId: number) => void;
  onClearQueue: () => void;
  onRunNow?: (taskId: number) => void;
  onOpenTasks?: () => void;
  compact?: boolean;
}

export function TaskQueuePanel({
  tasks,
  runnerStatus,
  onStopRunning,
  onRemoveQueued,
  onClearQueue,
  onRunNow,
  onOpenTasks,
  compact = false,
}: TaskQueuePanelProps) {
  const [now, setNow] = useState<Date>(() => new Date());

  useEffect(() => {
    const timer = window.setInterval(() => {
      setNow(new Date());
    }, SCHEDULE_LIMITS.UPCOMING_TICK_MS);
    return () => window.clearInterval(timer);
  }, []);

  const taskById = useMemo(() => new Map(tasks.map((t) => [t.id, t])), [tasks]);
  const queuedIds = runnerStatus.queued_task_ids ?? [];
  const queuedSet = useMemo(() => new Set(queuedIds), [queuedIds]);

  const activeTask =
    runnerStatus.active_task_id !== null
      ? taskById.get(runnerStatus.active_task_id)
      : undefined;

  const upcomingLimit = compact
    ? SCHEDULE_LIMITS.UPCOMING_RUNS_DASHBOARD_ITEMS
    : SCHEDULE_LIMITS.UPCOMING_RUNS_MAX_ITEMS;

  const upcomingRuns = useMemo(
    () => buildUpcomingTaskRuns(tasks, upcomingLimit, now),
    [tasks, upcomingLimit, now]
  );

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="panel-title row-inline-sm">
          <ListOrdered size={15} />
          <span>Đang chạy &amp; Lịch sắp chạy</span>
          {runnerStatus.is_running ? (
            <span className="tag tag-accent">
              <span className="dot-pulse" />
              Đang chạy
            </span>
          ) : (
            <span className="tag tag-neutral">Đang rảnh</span>
          )}
          {queuedIds.length > 0 && (
            <span className="tag tag-warn">{queuedIds.length} đang chờ</span>
          )}
        </div>

        {onOpenTasks && (
          <button type="button" className="btn btn-xs" onClick={onOpenTasks}>
            Xem đầy đủ
            <ArrowRight size={12} />
          </button>
        )}
      </div>

      <div className="panel-body">
        <div className="queue-panel-grid">
          {/* Cột trái: Phiên hiện tại & Hàng đợi */}
          <div className="queue-section">
            <div className="queue-section-head">
              <span className="text-xs font-medium text-secondary">
                Phiên hiện tại &amp; Hàng đợi ({queuedIds.length})
              </span>
              {queuedIds.length > 1 && (
                <button
                  type="button"
                  className="btn btn-xs btn-ghost"
                  onClick={onClearQueue}
                  title="Xóa toàn bộ nhiệm vụ đang chờ trong hàng đợi"
                >
                  Xóa hết
                </button>
              )}
            </div>

            {runnerStatus.is_running ? (
              <div className="queue-running-card">
                <div className="queue-running-info">
                  <span className="dot-pulse shrink-0" />
                  <div className="queue-item-text">
                    <div className="font-medium truncate-text">
                      {runnerStatus.active_task_name ?? "Phiên Chrome"}
                    </div>
                    {activeTask && (
                      <div className="row-inline-xs text-xs text-muted">
                        <span
                          className="color-dot color-dot-sm"
                          style={{ background: activeTask.account_color }}
                        />
                        <span className="truncate-text">{activeTask.account_name}</span>
                      </div>
                    )}
                  </div>
                </div>
                <button
                  type="button"
                  className="btn btn-xs btn-danger shrink-0"
                  onClick={onStopRunning}
                  title="Dừng phiên Chrome đang chạy"
                >
                  <Square size={10} />
                  Dừng
                </button>
              </div>
            ) : (
              <div className="queue-idle-note">
                Hiện không có phiên Chrome nào đang chạy.
              </div>
            )}

            {queuedIds.length === 0 ? (
              <div className="queue-empty-note">Chưa có nhiệm vụ nào đang chờ lượt.</div>
            ) : (
              <div className="queue-list">
                {queuedIds.map((id, idx) => {
                  const task = taskById.get(id);
                  return (
                    <div key={id} className="queue-item">
                      <span className="queue-pos-badge tabular">#{idx + 1}</span>
                      {task && (
                        <span
                          className="color-dot color-dot-sm shrink-0"
                          style={{ background: task.account_color }}
                        />
                      )}
                      <div className="queue-item-text">
                        <span className="font-medium truncate-text">
                          {task ? task.name : `Nhiệm vụ #${id}`}
                        </span>
                        {task && (
                          <span className="text-xs text-muted truncate-text">
                            {task.account_name}
                          </span>
                        )}
                      </div>
                      <button
                        type="button"
                        className="btn btn-xs btn-ghost shrink-0"
                        onClick={() => onRemoveQueued(id)}
                        title="Bỏ khỏi hàng đợi"
                        aria-label={`Bỏ ${task?.name ?? `#${id}`} khỏi hàng đợi`}
                      >
                        <X size={12} />
                      </button>
                    </div>
                  );
                })}
              </div>
            )}
          </div>

          {/* Cột phải: Lịch sắp chạy tới đây */}
          <div className="queue-section">
            <div className="queue-section-head">
              <span className="text-xs font-medium text-secondary row-inline-xs">
                <CalendarClock size={12} />
                Sắp chạy ({upcomingRuns.length} lượt gần nhất)
              </span>
            </div>

            {upcomingRuns.length === 0 ? (
              <div className="queue-empty-note">
                Chưa có nhiệm vụ nào bật lịch chạy tự động.
              </div>
            ) : (
              <div className="upcoming-list">
                {upcomingRuns.map((item) => {
                  const isBusy =
                    (runnerStatus.is_running &&
                      runnerStatus.active_task_id === item.task.id) ||
                    queuedSet.has(item.task.id);
                  const gapLabel =
                    item.gapFromPrevSameAccountMins === 0
                      ? "Trùng giờ"
                      : `Sát lượt trước (+${item.gapFromPrevSameAccountMins}p)`;
                  return (
                    <div
                      key={`${item.task.id}-${item.runAt.getTime()}`}
                      className={`upcoming-item ${
                        item.isCloseToPrevSameAccount ? "upcoming-item-close" : ""
                      }`}
                    >
                      <div className="upcoming-time">
                        <div className="font-medium tabular">
                          {formatNextRunLabel(item.runAt, now)}
                        </div>
                        <div className="text-xs text-muted tabular">
                          {formatCountdownLabel(item.runAt, now)}
                        </div>
                      </div>

                      <div className="queue-item-text">
                        <div className="font-medium truncate-text">{item.task.name}</div>
                        <div className="row-inline-xs text-xs text-muted">
                          <span
                            className="color-dot color-dot-sm"
                            style={{ background: item.task.account_color }}
                          />
                          <span className="truncate-text">{item.task.account_name}</span>
                        </div>
                      </div>

                      {item.isCloseToPrevSameAccount && (
                        <span
                          className="tag tag-xs tag-warn shrink-0"
                          title={`Cách lượt chạy trước của cùng tài khoản "${item.task.account_name}" chỉ ${item.gapFromPrevSameAccountMins} phút — nếu lượt trước chưa xong, lượt này sẽ xếp hàng chờ nối tiếp.`}
                        >
                          <AlertTriangle size={10} />
                          {gapLabel}
                        </span>
                      )}

                      {!compact && onRunNow && !isBusy && (
                        <button
                          type="button"
                          className="btn btn-xs btn-ghost shrink-0"
                          onClick={() => onRunNow(item.task.id)}
                          title="Đưa vào hàng đợi chạy ngay"
                          aria-label={`Chạy ngay ${item.task.name}`}
                        >
                          <Play size={11} />
                        </button>
                      )}
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

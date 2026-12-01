import { useCallback, useMemo, useState } from "react";
import { Play, Plus, Square } from "lucide-react";
import { ScheduleWarningsBanner } from "../components/tasks/ScheduleWarningsBanner";
import { TaskFormModal } from "../components/tasks/TaskFormModal";
import { TaskQueuePanel } from "../components/tasks/TaskQueuePanel";
import { TaskRow } from "../components/tasks/TaskRow";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { createEmptyTaskForm, TASK_LIMITS } from "../constants/defaults";
import {
  AUTHOR_FILTER_MODE,
  isPostReadyToReply,
  TASKS_PAGE_TAB,
  TASKS_PAGE_TAB_OPTIONS,
} from "../constants/statusMaps";
import { api } from "../lib/api";
import type {
  Account,
  AuthorSuggestion,
  Rule,
  RunnerStatus,
  ScrapedPost,
  Task,
  TasksPageTab,
  TaskUpsert,
} from "../types";
import { formatError } from "../utils/error";
import {
  analyzeAllTasksScheduleSummary,
  normalizeLegacyCronToFriendly,
  parseSchedule,
} from "../utils/schedule";

interface Props {
  tasks: Task[];
  posts: ScrapedPost[];
  accounts: Account[];
  rules: Rule[];
  runnerStatus: RunnerStatus;
  activeTab: TasksPageTab;
  onTabChange: (tab: TasksPageTab) => void;
  onRefresh: () => void;
  onNotify: (msg: string) => void;
  onStopRunning: () => void;
  onRemoveQueued: (taskId: number) => void;
  onClearQueue: () => void;
}

export function TasksPage({
  tasks,
  posts,
  accounts,
  rules,
  runnerStatus,
  activeTab,
  onTabChange,
  onRefresh,
  onNotify,
  onStopRunning,
  onRemoveQueued,
  onClearQueue,
}: Props) {
  const [modalOpen, setModalOpen] = useState(false);
  const [form, setForm] = useState<TaskUpsert>(() => createEmptyTaskForm(0, 0));
  const [deletingTask, setDeletingTask] = useState<Task | null>(null);
  const [replyingTaskId, setReplyingTaskId] = useState<number | null>(null);
  const [authorSuggestions, setAuthorSuggestions] = useState<AuthorSuggestion[]>([]);

  const replyableCountByTask = useMemo(() => {
    const counts: Record<number, number> = {};
    for (const p of posts) {
      if (isPostReadyToReply(p)) {
        counts[p.task_id] = (counts[p.task_id] ?? 0) + 1;
      }
    }
    return counts;
  }, [posts]);

  const scheduleSummary = useMemo(
    () => analyzeAllTasksScheduleSummary(tasks),
    [tasks]
  );

  const queuePositionByTaskId = useMemo(() => {
    const map = new Map<number, number>();
    (runnerStatus.queued_task_ids ?? []).forEach((id, idx) => {
      map.set(id, idx + 1);
    });
    return map;
  }, [runnerStatus.queued_task_ids]);

  const loadAuthorSuggestions = useCallback(async () => {
    try {
      const list = await api.listAuthorSuggestions();
      setAuthorSuggestions(list);
    } catch {
      // ignore suggestion fetch errors
    }
  }, []);

  const handleDeleteSavedAuthor = async (name: string) => {
    try {
      await api.deleteSavedAuthor(name);
      await loadAuthorSuggestions();
    } catch (err) {
      onNotify(`Lỗi xóa gợi ý tác giả: ${formatError(err)}`);
    }
  };

  const openCreate = () => {
    setForm(createEmptyTaskForm(accounts[0]?.id ?? 0, rules[0]?.id ?? 0));
    setModalOpen(true);
    void loadAuthorSuggestions();
  };

  const openEdit = (t: Task) => {
    setForm({
      id: t.id,
      name: t.name,
      account_id: t.account_id,
      target_url: t.target_url,
      rule_id: t.rule_id,
      schedule_time: normalizeLegacyCronToFriendly(t.schedule_time),
      schedule_enabled: t.schedule_enabled,
      mode: t.mode,
      max_posts: t.max_posts,
      time_window_minutes: t.time_window_minutes ?? 0,
      max_replies_per_day: t.max_replies_per_day,
      delay_min_sec: t.delay_min_sec,
      delay_max_sec: t.delay_max_sec,
      reply_delay_min_sec: t.reply_delay_min_sec ?? TASK_LIMITS.DEFAULT_REPLY_DELAY_MIN_SEC,
      reply_delay_max_sec: t.reply_delay_max_sec ?? TASK_LIMITS.DEFAULT_REPLY_DELAY_MAX_SEC,
      close_tab_after_run: t.close_tab_after_run,
      like_before_comment: t.like_before_comment ?? true,
      author_filter_mode: t.author_filter_mode ?? AUTHOR_FILTER_MODE.ALL,
      author_filter_names: t.author_filter_names ?? [],
    });
    setModalOpen(true);
    void loadAuthorSuggestions();
  };

  const saveForm = async () => {
    if (!form.name.trim()) {
      onNotify("Vui lòng nhập tên nhiệm vụ");
      return;
    }
    if (!form.target_url.trim().startsWith("http")) {
      onNotify("Đường dẫn Page / Group Facebook phải bắt đầu bằng https://");
      return;
    }
    if (!form.account_id || !form.rule_id) {
      onNotify("Vui lòng chọn tài khoản và quy tắc nhận diện");
      return;
    }
    if (form.delay_min_sec > form.delay_max_sec) {
      onNotify("Độ trễ tối thiểu không được lớn hơn độ trễ tối đa");
      return;
    }
    if (form.reply_delay_min_sec > form.reply_delay_max_sec) {
      onNotify("Độ trễ bình luận tối thiểu không được lớn hơn độ trễ tối đa");
      return;
    }
    if (
      form.author_filter_mode !== AUTHOR_FILTER_MODE.ALL &&
      form.author_filter_names.length === 0
    ) {
      onNotify("Vui lòng thêm ít nhất 1 tên tác giả hoặc chọn 'Tất cả tác giả'");
      return;
    }
    if (form.schedule_enabled) {
      const parsedSchedule = parseSchedule(form.schedule_time);
      if (!parsedSchedule.valid) {
        onNotify(parsedSchedule.error ?? "Lịch chạy tự động chưa hợp lệ");
        return;
      }
    }
    try {
      await api.upsertTask(form);
      setModalOpen(false);
      onNotify(form.id ? "Đã cập nhật nhiệm vụ" : "Đã tạo nhiệm vụ mới");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi lưu nhiệm vụ: ${formatError(err)}`);
    }
  };

  const confirmDelete = async () => {
    if (!deletingTask) return;
    const id = deletingTask.id;
    setDeletingTask(null);
    try {
      await api.deleteTask(id);
      onNotify("Đã xóa nhiệm vụ");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi xóa: ${formatError(err)}`);
    }
  };

  const handleRunNow = async (taskId: number) => {
    try {
      await api.runTaskNow(taskId);
      onNotify("Đã đưa nhiệm vụ vào hàng đợi chạy");
    } catch (err) {
      onNotify(`Không thể chạy: ${formatError(err)}`);
    }
  };

  const handleRunAll = async () => {
    if (tasks.length === 0) return;
    let queued = 0;
    for (const t of tasks) {
      try {
        await api.runTaskNow(t.id);
        queued += 1;
      } catch {
        // Bỏ qua nếu nhiệm vụ đã nằm trong hàng đợi
      }
    }
    if (queued > 0) {
      onNotify(`Đã đưa ${queued}/${tasks.length} nhiệm vụ vào hàng đợi chạy lần lượt`);
    } else {
      onNotify("Tất cả nhiệm vụ đã nằm trong hàng đợi");
    }
  };

  const handleReplyTaskPosts = async (task: Task) => {
    setReplyingTaskId(task.id);
    try {
      const res = await api.replyTaskPosts(task.id);
      if (res.total === 0) {
        onNotify(`Không có bài viết nào đủ điều kiện gửi cho "${task.name}"`);
      } else {
        onNotify(
          `Đã gửi bình luận cho "${task.name}": thành công ${res.sent}/${res.total}${
            res.failed > 0 ? `, lỗi ${res.failed}` : ""
          }`
        );
      }
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi gửi bình luận hàng loạt: ${formatError(err)}`);
    } finally {
      setReplyingTaskId(null);
    }
  };

  const queuedCount = runnerStatus.queued_task_ids?.length ?? 0;
  const scheduledCount = useMemo(
    () => tasks.filter((t) => t.schedule_enabled).length,
    [tasks]
  );

  return (
    <div className="stack-lg">
      <div className="tasks-top-bar">
        <div className="filter-tabs" role="tablist">
          {TASKS_PAGE_TAB_OPTIONS.map((tab) => {
            const isActive = activeTab === tab.key;
            return (
              <button
                key={tab.key}
                type="button"
                role="tab"
                aria-selected={isActive}
                className={`filter-tab ${isActive ? "active" : ""}`}
                onClick={() => onTabChange(tab.key)}
              >
                {tab.key === TASKS_PAGE_TAB.QUEUE && runnerStatus.is_running && (
                  <span className="dot-pulse" />
                )}
                {tab.label}
                {tab.key === TASKS_PAGE_TAB.LIST && (
                  <span className="filter-tab-count">{tasks.length}</span>
                )}
                {tab.key === TASKS_PAGE_TAB.QUEUE &&
                  (queuedCount > 0 ? (
                    <span className="filter-tab-count">{queuedCount} chờ</span>
                  ) : runnerStatus.is_running ? (
                    <span className="filter-tab-count">1 chạy</span>
                  ) : null)}
              </button>
            );
          })}
        </div>

        <div className="row-inline">
          {runnerStatus.is_running && (
            <button type="button" className="btn btn-danger" onClick={onStopRunning}>
              <Square size={13} />
              Dừng phiên đang chạy
            </button>
          )}
          {tasks.length > 1 && (
            <button
              type="button"
              className="btn"
              onClick={handleRunAll}
              disabled={replyingTaskId !== null}
              title="Đưa tất cả nhiệm vụ vào hàng đợi để chạy lần lượt"
            >
              <Play size={13} />
              Chạy tất cả ({tasks.length})
            </button>
          )}
          <button
            type="button"
            className="btn btn-primary"
            onClick={openCreate}
            disabled={accounts.length === 0 || rules.length === 0}
          >
            <Plus size={14} />
            Tạo nhiệm vụ
          </button>
        </div>
      </div>

      {activeTab === TASKS_PAGE_TAB.QUEUE ? (
        <TaskQueuePanel
          tasks={tasks}
          runnerStatus={runnerStatus}
          onStopRunning={onStopRunning}
          onRemoveQueued={onRemoveQueued}
          onClearQueue={onClearQueue}
          onRunNow={handleRunNow}
        />
      ) : (
        <div className="panel">
          <div className="panel-header">
            <div className="panel-title">Danh sách nhiệm vụ ({tasks.length})</div>
            <span className="text-xs text-muted">
              {scheduledCount} đang bật lịch tự động
            </span>
          </div>

          {scheduleSummary.accountAlerts.length > 0 && (
            <div className="tasks-schedule-alerts">
              {scheduleSummary.accountAlerts.map((alert) => (
                <ScheduleWarningsBanner
                  key={alert.accountId}
                  warnings={alert.warnings}
                  prefixNote={`${alert.accountName} (${alert.enabledTaskCount} nhiệm vụ · ${alert.totalDailyRuns} lượt/ngày):`}
                  compact
                />
              ))}
            </div>
          )}

          {tasks.length === 0 ? (
            <div className="empty-state">
              Chưa có nhiệm vụ nào. Bấm <b>Tạo nhiệm vụ</b> ở góc trên phải để chỉ định 1 tài khoản
              hàng ngày vào Page Facebook lướt bài và đánh giá theo mẫu.
            </div>
          ) : (
            <div className="task-list">
              {tasks.map((t) => (
                <TaskRow
                  key={t.id}
                  task={t}
                  isRunning={runnerStatus.is_running && runnerStatus.active_task_id === t.id}
                  queuePosition={queuePositionByTaskId.get(t.id) ?? null}
                  replyableCount={replyableCountByTask[t.id] ?? 0}
                  replying={replyingTaskId === t.id}
                  warnings={scheduleSummary.warningsByTaskId[t.id]}
                  onRunNow={() => handleRunNow(t.id)}
                  onRemoveFromQueue={() => onRemoveQueued(t.id)}
                  onReplyAll={() => handleReplyTaskPosts(t)}
                  onEdit={() => openEdit(t)}
                  onRequestDelete={() => setDeletingTask(t)}
                />
              ))}
            </div>
          )}
        </div>
      )}

      <TaskFormModal
        open={modalOpen}
        form={form}
        tasks={tasks}
        accounts={accounts}
        rules={rules}
        authorSuggestions={authorSuggestions}
        onDeleteSavedAuthor={handleDeleteSavedAuthor}
        onChange={setForm}
        onClose={() => setModalOpen(false)}
        onSave={saveForm}
      />

      <ConfirmDialog
        open={deletingTask !== null}
        title="Xóa nhiệm vụ?"
        message={
          deletingTask
            ? `Bạn có chắc muốn xóa nhiệm vụ "${deletingTask.name}"? Các bài viết thuộc nhiệm vụ này cũng sẽ bị xóa.`
            : ""
        }
        confirmLabel="Xóa nhiệm vụ"
        onConfirm={confirmDelete}
        onCancel={() => setDeletingTask(null)}
      />
    </div>
  );
}

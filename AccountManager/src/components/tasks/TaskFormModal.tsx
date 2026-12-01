import { useEffect, useMemo, useState } from "react";
import { AlertTriangle, CalendarClock, Globe, ShieldCheck } from "lucide-react";
import { TASK_LIMITS, URLS } from "../../constants/defaults";
import {
  TASK_FORM_TAB,
  TASK_FORM_TAB_OPTIONS,
  TASK_MODE,
  TASK_MODE_OPTIONS,
} from "../../constants/statusMaps";
import type {
  Account,
  AuthorSuggestion,
  Rule,
  Task,
  TaskFormTab,
  TaskUpsert,
} from "../../types";
import {
  analyzeTaskScheduleWarnings,
  describeScheduleShort,
  suggestStaggeredSchedule,
} from "../../utils/schedule";
import { CustomSelect } from "../ui/CustomSelect";
import { HelpTip } from "../ui/HelpTip";
import { Modal } from "../ui/Modal";
import { AuthorFilterPicker } from "./AuthorFilterPicker";
import { ScheduleTimesPicker } from "./ScheduleTimesPicker";
import { ScheduleWarningsBanner } from "./ScheduleWarningsBanner";
import { TimeWindowPicker } from "./TimeWindowPicker";

interface TaskFormModalProps {
  open: boolean;
  form: TaskUpsert;
  tasks: Task[];
  accounts: Account[];
  rules: Rule[];
  authorSuggestions: AuthorSuggestion[];
  onDeleteSavedAuthor: (name: string) => void;
  onChange: (next: TaskUpsert) => void;
  onClose: () => void;
  onSave: () => void;
}

export function TaskFormModal({
  open,
  form,
  tasks,
  accounts,
  rules,
  authorSuggestions,
  onDeleteSavedAuthor,
  onChange,
  onClose,
  onSave,
}: TaskFormModalProps) {
  const [activeTab, setActiveTab] = useState<TaskFormTab>(TASK_FORM_TAB.SOURCE);

  useEffect(() => {
    if (open) {
      setActiveTab(TASK_FORM_TAB.SOURCE);
    }
  }, [open, form.id]);

  const selectedAccount = useMemo(
    () => accounts.find((a) => a.id === form.account_id),
    [accounts, form.account_id]
  );

  const scheduleWarnings = useMemo(
    () =>
      analyzeTaskScheduleWarnings(
        {
          id: form.id,
          account_id: form.account_id,
          schedule_time: form.schedule_time,
          schedule_enabled: form.schedule_enabled,
          mode: form.mode,
          max_replies_per_day: form.max_replies_per_day,
        },
        tasks,
        selectedAccount?.shortcut_name
      ),
    [
      form.id,
      form.account_id,
      form.schedule_time,
      form.schedule_enabled,
      form.mode,
      form.max_replies_per_day,
      tasks,
      selectedAccount?.shortcut_name,
    ]
  );

  const suggestedSchedule = useMemo(
    () =>
      suggestStaggeredSchedule(
        {
          id: form.id,
          account_id: form.account_id,
          schedule_time: form.schedule_time,
          schedule_enabled: form.schedule_enabled,
          mode: form.mode,
          max_replies_per_day: form.max_replies_per_day,
        },
        tasks
      ),
    [
      form.id,
      form.account_id,
      form.schedule_time,
      form.schedule_enabled,
      form.mode,
      form.max_replies_per_day,
      tasks,
    ]
  );

  const sameAccountScheduledPeers = useMemo(
    () =>
      tasks.filter(
        (t) =>
          t.id !== form.id &&
          t.account_id === form.account_id &&
          t.schedule_enabled
      ),
    [tasks, form.id, form.account_id]
  );

  const hasDangerWarning = scheduleWarnings.some((w) => w.severity === "danger");
  const isAutoReply = form.mode === TASK_MODE.AUTO_REPLY;
  const scheduleSummary = describeScheduleShort(form.schedule_time, form.schedule_enabled);

  return (
    <Modal
      open={open}
      title={form.id ? "Chỉnh sửa nhiệm vụ" : "Tạo nhiệm vụ mới"}
      className="modal-card-task"
      onClose={onClose}
      footer={
        <div className="task-modal-footer">
          <div className="task-modal-summary">
            <span className="tag tag-neutral">{scheduleSummary}</span>
            <span className={`tag ${isAutoReply ? "tag-warn" : "tag-neutral"}`}>
              {isAutoReply ? "Tự trả lời" : "Chờ duyệt tay"}
            </span>
            {form.schedule_enabled && scheduleWarnings.length > 0 && (
              <button
                type="button"
                className={`tag ${hasDangerWarning ? "tag-danger" : "tag-warn"} task-summary-warn-btn`}
                onClick={() => setActiveTab(TASK_FORM_TAB.SCHEDULE)}
                title="Bấm để xem cảnh báo lịch chạy"
              >
                <AlertTriangle size={11} />
                {scheduleWarnings.length} lưu ý
              </button>
            )}
          </div>

          <div className="row-inline">
            <button type="button" className="btn" onClick={onClose}>
              Hủy
            </button>
            <button type="button" className="btn btn-primary" onClick={onSave}>
              Lưu nhiệm vụ
            </button>
          </div>
        </div>
      }
    >
      {/* Thanh điều hướng 3 tab */}
      <div className="task-modal-tabs" role="tablist">
        {TASK_FORM_TAB_OPTIONS.map((tab) => {
          const isActive = activeTab === tab.key;
          return (
            <button
              key={tab.key}
              type="button"
              role="tab"
              aria-selected={isActive}
              className={`task-modal-tab ${isActive ? "active" : ""}`}
              onClick={() => setActiveTab(tab.key)}
            >
              {tab.key === TASK_FORM_TAB.SOURCE && <Globe size={14} />}
              {tab.key === TASK_FORM_TAB.SCHEDULE && <CalendarClock size={14} />}
              {tab.key === TASK_FORM_TAB.BEHAVIOR && <ShieldCheck size={14} />}
              <span>{tab.label}</span>
              {tab.key === TASK_FORM_TAB.SCHEDULE && form.schedule_enabled && (
                <span className="tag tag-xs tag-success">Bật</span>
              )}
              {tab.key === TASK_FORM_TAB.SCHEDULE &&
                form.schedule_enabled &&
                scheduleWarnings.length > 0 && (
                  <span
                    className={`task-tab-dot ${hasDangerWarning ? "danger" : "warn"}`}
                    title={`${scheduleWarnings.length} lưu ý lịch chạy`}
                  />
                )}
            </button>
          );
        })}
      </div>

      {/* Tab 1: Nguồn quét & Bộ lọc */}
      {activeTab === TASK_FORM_TAB.SOURCE && (
        <div className="task-tab-body">
          <div className="field">
            <label>Tên nhiệm vụ</label>
            <input
              className="input"
              value={form.name}
              onChange={(e) => onChange({ ...form, name: e.target.value })}
              placeholder="Ví dụ: Quét nhóm Gia sư Hà Nội"
            />
          </div>

          <div className="form-grid">
            <div className="field">
              <label>Tài khoản Chrome</label>
              <CustomSelect
                value={String(form.account_id)}
                onChange={(v) => onChange({ ...form, account_id: Number(v) })}
                placeholder="Chọn tài khoản..."
                searchPlaceholder="Tìm tài khoản..."
                options={accounts.map((a) => ({
                  value: String(a.id),
                  label: a.shortcut_name,
                  meta: a.profile_dir,
                  colorDot: a.theme_color,
                }))}
              />
            </div>

            <div className="field">
              <label>Quy tắc chấm AI</label>
              <CustomSelect
                value={String(form.rule_id)}
                onChange={(v) => onChange({ ...form, rule_id: Number(v) })}
                placeholder="Chọn quy tắc..."
                searchPlaceholder="Tìm quy tắc..."
                options={rules.map((r) => ({
                  value: String(r.id),
                  label: r.name,
                }))}
              />
            </div>
          </div>

          <div className="field">
            <label>
              Đường dẫn Page / Group Facebook
              <HelpTip text="Với Group Facebook, app tự chuyển sang sắp xếp bài mới nhất khi quét." />
            </label>
            <input
              className="input"
              value={form.target_url}
              onChange={(e) => onChange({ ...form, target_url: e.target.value })}
              placeholder={URLS.FACEBOOK_GROUP_PLACEHOLDER}
            />
          </div>

          <div className="task-section-divider" />

          <TimeWindowPicker
            minutes={form.time_window_minutes}
            onChange={(time_window_minutes) => onChange({ ...form, time_window_minutes })}
          />

          <AuthorFilterPicker
            mode={form.author_filter_mode}
            names={form.author_filter_names}
            suggestions={authorSuggestions}
            onModeChange={(author_filter_mode) => onChange({ ...form, author_filter_mode })}
            onNamesChange={(author_filter_names) => onChange({ ...form, author_filter_names })}
            onDeleteSavedAuthor={onDeleteSavedAuthor}
          />
        </div>
      )}

      {/* Tab 2: Lịch chạy */}
      {activeTab === TASK_FORM_TAB.SCHEDULE && (
        <div className="task-tab-body">
          <div className="task-section-card">
            <div className="task-toggle-row">
              <div>
                <div className="text-sm font-medium">Tự động chạy theo lịch</div>
                <div className="text-xs text-muted">
                  {form.schedule_enabled
                    ? "App sẽ tự động đưa nhiệm vụ vào hàng đợi theo lịch bên dưới."
                    : "Đang ở chế độ chạy tay (chỉ chạy khi bạn bấm 'Chạy ngay')."}
                </div>
              </div>
              <button
                type="button"
                role="switch"
                aria-checked={form.schedule_enabled}
                className={`toggle-switch ${form.schedule_enabled ? "on" : ""}`}
                onClick={() =>
                  onChange({ ...form, schedule_enabled: !form.schedule_enabled })
                }
                aria-label="Bật hoặc tắt tự động chạy theo lịch"
              >
                <span className="toggle-switch-thumb" />
              </button>
            </div>
          </div>

          {form.schedule_enabled ? (
            <>
              <ScheduleTimesPicker
                value={form.schedule_time}
                onChange={(schedule_time) => onChange({ ...form, schedule_time })}
              />
              {sameAccountScheduledPeers.length > 0 && (
                <div className="peer-schedules-card">
                  <div className="text-xs font-medium text-secondary">
                    Lịch đang bật trên tài khoản &quot;
                    {selectedAccount?.shortcut_name ?? ""}&quot; (
                    {sameAccountScheduledPeers.length} nhiệm vụ khác):
                  </div>
                  <div className="peer-schedules-list">
                    {sameAccountScheduledPeers.map((peer) => (
                      <div key={peer.id} className="peer-schedule-row">
                        <span className="truncate-text">{peer.name}</span>
                        <span className="tag tag-xs tag-neutral shrink-0">
                          {describeScheduleShort(peer.schedule_time, true)}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              )}
              <ScheduleWarningsBanner
                warnings={scheduleWarnings}
                suggestedSchedule={suggestedSchedule}
                onApplySuggestion={(next) => onChange({ ...form, schedule_time: next })}
              />
            </>
          ) : (
            <div className="task-schedule-off-hint">
              Bật công tắc <b>Tự động chạy theo lịch</b> ở trên để thiết lập lặp định kỳ (mỗi
              15 phút, 1 tiếng...) hoặc đặt các mốc giờ cố định theo ngày trong tuần.
            </div>
          )}
        </div>
      )}

      {/* Tab 3: Hành vi & An toàn */}
      {activeTab === TASK_FORM_TAB.BEHAVIOR && (
        <div className="task-tab-body">
          <div className="field">
            <label>Chế độ sau khi quét &amp; chấm AI</label>
            <div className="mode-choice-grid">
              {TASK_MODE_OPTIONS.map((opt) => {
                const selected = form.mode === opt.key;
                return (
                  <button
                    key={opt.key}
                    type="button"
                    className={`mode-choice-card ${selected ? "selected" : ""}`}
                    onClick={() => onChange({ ...form, mode: opt.key })}
                  >
                    <div className="mode-choice-title">{opt.label}</div>
                    <div className="mode-choice-desc">{opt.description}</div>
                  </button>
                );
              })}
            </div>
          </div>

          <div className="form-grid">
            <div className="field">
              <label>
                Số bài mới tối đa / phiên
                <HelpTip text="Đủ số bài mới này trình duyệt sẽ dừng cuộn sớm." />
              </label>
              <input
                className="input tabular"
                type="number"
                min={TASK_LIMITS.MAX_POSTS_MIN}
                max={TASK_LIMITS.MAX_POSTS_MAX}
                value={form.max_posts}
                onChange={(e) => onChange({ ...form, max_posts: Number(e.target.value) })}
              />
            </div>

            <div className="field">
              <label>
                Giới hạn bình luận / ngày
                <HelpTip text="Đặt 0 nếu không giới hạn. Chạm ngưỡng trong ngày của tài khoản này sẽ tự dừng gửi để bảo vệ nick." />
              </label>
              <input
                className="input tabular"
                type="number"
                min={TASK_LIMITS.MAX_REPLIES_PER_DAY_MIN}
                max={TASK_LIMITS.MAX_REPLIES_PER_DAY_MAX}
                value={form.max_replies_per_day}
                onChange={(e) =>
                  onChange({
                    ...form,
                    max_replies_per_day: Math.max(0, Number(e.target.value)),
                  })
                }
              />
            </div>
          </div>

          <div className="task-section-card">
            <div className="text-xs font-medium text-secondary">
              Độ trễ thao tác ngẫu nhiên (hạn chế spam)
            </div>

            <div className="range-input-row">
              <span className="range-input-label">
                Cuộn trang khi quét
                <HelpTip text="Khoảng nghỉ ngẫu nhiên giữa các lần cuộn trang khi quét bài." />
              </span>
              <div className="row-inline-xs">
                <input
                  className="input tabular w-72"
                  type="number"
                  min={TASK_LIMITS.DELAY_MIN_SEC_MIN}
                  max={TASK_LIMITS.DELAY_MIN_SEC_MAX}
                  value={form.delay_min_sec}
                  onChange={(e) =>
                    onChange({ ...form, delay_min_sec: Number(e.target.value) })
                  }
                />
                <span className="text-xs text-muted">–</span>
                <input
                  className="input tabular w-72"
                  type="number"
                  min={TASK_LIMITS.DELAY_MAX_SEC_MIN}
                  max={TASK_LIMITS.DELAY_MAX_SEC_MAX}
                  value={form.delay_max_sec}
                  onChange={(e) =>
                    onChange({ ...form, delay_max_sec: Number(e.target.value) })
                  }
                />
                <span className="text-xs text-muted">giây</span>
              </div>
            </div>

            <div className="range-input-row">
              <span className="range-input-label">
                Giữa các bình luận
                <HelpTip text="Thời gian chờ ngẫu nhiên giữa mỗi lần gửi bình luận để hạn chế bị Facebook đánh dấu spam." />
              </span>
              <div className="row-inline-xs">
                <input
                  className="input tabular w-72"
                  type="number"
                  min={TASK_LIMITS.REPLY_DELAY_MIN_SEC_MIN}
                  max={TASK_LIMITS.REPLY_DELAY_MIN_SEC_MAX}
                  value={form.reply_delay_min_sec}
                  onChange={(e) =>
                    onChange({ ...form, reply_delay_min_sec: Number(e.target.value) })
                  }
                />
                <span className="text-xs text-muted">–</span>
                <input
                  className="input tabular w-72"
                  type="number"
                  min={TASK_LIMITS.REPLY_DELAY_MAX_SEC_MIN}
                  max={TASK_LIMITS.REPLY_DELAY_MAX_SEC_MAX}
                  value={form.reply_delay_max_sec}
                  onChange={(e) =>
                    onChange({ ...form, reply_delay_max_sec: Number(e.target.value) })
                  }
                />
                <span className="text-xs text-muted">giây</span>
              </div>
            </div>
          </div>

          <div className="task-section-card">
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={form.like_before_comment}
                onChange={(e) =>
                  onChange({ ...form, like_before_comment: e.target.checked })
                }
              />
              Tự động Like bài viết trước khi bình luận
            </label>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={form.close_tab_after_run}
                onChange={(e) =>
                  onChange({ ...form, close_tab_after_run: e.target.checked })
                }
              />
              Tự động đóng tab trình duyệt sau khi xong
            </label>
          </div>
        </div>
      )}
    </Modal>
  );
}

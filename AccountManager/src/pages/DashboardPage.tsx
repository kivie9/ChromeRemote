import {
  AlertCircle,
  CheckCircle2,
  Circle,
  FileSearch,
  Globe,
  Sparkles,
  Users,
} from "lucide-react";
import { TaskQueuePanel } from "../components/tasks/TaskQueuePanel";
import { MATCH_MODE, POST_STATUS, usesAiMode } from "../constants/statusMaps";
import type {
  DashboardSummary,
  NavKey,
  PostDateRange,
  PostFilter,
  Rule,
  RunnerStatus,
  Task,
} from "../types";
import { DASHBOARD_DATE_OPTIONS } from "../utils/dashboardStats";

interface DashboardPageProps {
  summary: DashboardSummary;
  dateRange: PostDateRange;
  onDateRangeChange: (range: PostDateRange) => void;
  hasAccounts: boolean;
  tasks: Task[];
  rules: Rule[];
  runnerStatus: RunnerStatus;
  hasActiveAi: boolean;
  onNavigate: (nav: NavKey) => void;
  onNavigatePosts: (filter: PostFilter) => void;
  onStopRunning: () => void;
  onRemoveQueued: (taskId: number) => void;
  onClearQueue: () => void;
  onOpenTaskQueue: () => void;
}

export function DashboardPage({
  summary,
  dateRange,
  onDateRangeChange,
  hasAccounts,
  tasks,
  rules,
  runnerStatus,
  hasActiveAi,
  onNavigate,
  onNavigatePosts,
  onStopRunning,
  onRemoveQueued,
  onClearQueue,
  onOpenTaskQueue,
}: DashboardPageProps) {
  const maxDailyValue = Math.max(
    ...summary.daily.map((d) => Math.max(d.scanned, d.matched, d.replied)),
    1
  );

  const setupSteps = [
    {
      step: "1. Tài khoản Chrome",
      desc: "Đồng bộ profiles.csv và bấm Mở Chrome đăng nhập Facebook.",
      done: hasAccounts,
      nav: "accounts" as NavKey,
    },
    {
      step: "2. Cấu hình AI",
      desc: "Bật ít nhất 1 API/CLI AI để tự động đọc & chấm bài viết.",
      done: hasActiveAi || rules.some((r) => r.match_mode === MATCH_MODE.KEYWORD),
      nav: "ai" as NavKey,
    },
    {
      step: "3. Quy tắc & Prompt",
      desc: "Chọn Prompt mẫu hoặc viết tiêu chí nhận diện + mẫu trả lời.",
      done: rules.some((r) =>
        usesAiMode(r.match_mode)
          ? r.ai_prompt.trim().length > 0
          : Boolean(r.must_keywords.trim() || r.any_keywords.trim() || r.regex_pattern.trim())
      ),
      nav: "rules" as NavKey,
    },
    {
      step: "4. Nhiệm vụ hẹn giờ",
      desc: "Gắn link Group, chọn nhiều khung giờ/ngày và bật tự trả lời.",
      done: tasks.length > 0,
      nav: "tasks" as NavKey,
    },
  ];

  return (
    <div className="stack-lg">
      {/* Thanh chọn khoảng thời gian */}
      <div className="row-between flex-wrap">
        <div className="text-sm text-secondary">
          Tổng hợp hoạt động quét bài, chấm AI và gửi bình luận
        </div>
        <div className="row-inline-xs">
          {DASHBOARD_DATE_OPTIONS.map((opt) => (
            <button
              key={opt.key}
              type="button"
              className={`btn btn-xs ${dateRange === opt.key ? "btn-primary" : ""}`}
              onClick={() => onDateRangeChange(opt.key)}
            >
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      {/* Chỉ hiện nhắc thiết lập khi thực sự còn bước chưa xong */}
      {setupSteps.some((s) => !s.done) && (
        <div className="panel">
          <div className="panel-header">
            <div className="panel-title">Thiết lập ban đầu</div>
            <span className="text-xs text-muted">
              {setupSteps.filter((s) => s.done).length}/{setupSteps.length} hoàn tất
            </span>
          </div>
          <div className="panel-body">
            <div className="setup-steps">
              {setupSteps.map((s) => (
                <button
                  key={s.step}
                  type="button"
                  className={`setup-step-card ${s.done ? "setup-step-done" : ""}`}
                  onClick={() => onNavigate(s.nav)}
                >
                  <div className="setup-step-head">
                    <span>{s.step}</span>
                    {s.done ? (
                      <CheckCircle2 size={14} className="text-success shrink-0" />
                    ) : (
                      <Circle size={14} className="text-muted shrink-0" />
                    )}
                  </div>
                  <div className="setup-step-desc">{s.desc}</div>
                </button>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* 4 thẻ KPI tổng quan */}
      <div className="stats-row">
        <button
          type="button"
          className="stat-card stat-card-btn"
          onClick={() => onNavigatePosts("all")}
        >
          <div className="row-between">
            <span className="stat-label">Bài đã quét</span>
            <FileSearch size={15} className="text-muted" />
          </div>
          <div className="stat-value tabular">{summary.total_scanned}</div>
          <div className="stat-sub">
            Hôm nay: +{summary.scanned_today} · Chờ chấm: {summary.new_posts}
          </div>
        </button>

        <button
          type="button"
          className="stat-card stat-card-btn"
          onClick={() => onNavigatePosts(POST_STATUS.PENDING_APPROVAL)}
        >
          <div className="row-between">
            <span className="stat-label">Tỉ lệ AI khớp</span>
            <Sparkles size={15} className="text-muted" />
          </div>
          <div className="stat-value tabular">{summary.match_rate}%</div>
          <div className="stat-sub">
            Khớp {summary.matched} / {summary.evaluated} bài đã chấm
          </div>
        </button>

        <button
          type="button"
          className="stat-card stat-card-btn"
          onClick={() => onNavigatePosts(POST_STATUS.REPLIED)}
        >
          <div className="row-between">
            <span className="stat-label">Đã bình luận</span>
            <CheckCircle2 size={15} className="text-success" />
          </div>
          <div className="stat-value tabular text-success">{summary.replied}</div>
          <div className="stat-sub">Hôm nay đã gửi: {summary.replied_today}</div>
        </button>

        <button
          type="button"
          className="stat-card stat-card-btn"
          onClick={() =>
            onNavigatePosts(
              summary.failed > 0 ? POST_STATUS.FAILED : POST_STATUS.PENDING_APPROVAL
            )
          }
        >
          <div className="row-between">
            <span className="stat-label">Chờ duyệt / Lỗi</span>
            <AlertCircle
              size={15}
              className={summary.failed > 0 ? "text-danger" : "text-muted"}
            />
          </div>
          <div className="stat-value tabular">
            {summary.pending}
            {summary.failed > 0 && (
              <span className="text-danger text-sm" style={{ marginLeft: 6 }}>
                ({summary.failed} lỗi)
              </span>
            )}
          </div>
          <div className="stat-sub">Bấm để mở danh sách xử lý ngay</div>
        </button>
      </div>

      {/* Biểu đồ hoạt động 7 ngày gần nhất */}
      <div className="panel">
        <div className="panel-header">
          <div className="panel-title">Xu hướng 7 ngày gần nhất</div>
          <div className="row-inline text-xs text-secondary">
            <span className="row-inline-xs">
              <span className="dash-legend-dot dash-bar-scanned" />
              Đã quét
            </span>
            <span className="row-inline-xs">
              <span className="dash-legend-dot dash-bar-matched" />
              AI khớp
            </span>
            <span className="row-inline-xs">
              <span className="dash-legend-dot dash-bar-replied" />
              Đã bình luận
            </span>
          </div>
        </div>
        <div className="panel-body">
          <div className="dash-chart">
            {summary.daily.map((d) => {
              const hScanned = Math.round((d.scanned / maxDailyValue) * 100);
              const hMatched = Math.round((d.matched / maxDailyValue) * 100);
              const hReplied = Math.round((d.replied / maxDailyValue) * 100);
              return (
                <div
                  key={d.date_key}
                  className="dash-chart-col"
                  title={`${d.label}: Quét ${d.scanned} · AI khớp ${d.matched} · Đã bình luận ${d.replied}`}
                >
                  <div className="dash-bars">
                    <div
                      className="dash-bar dash-bar-scanned"
                      style={{ height: `${Math.max(hScanned, d.scanned > 0 ? 6 : 2)}%` }}
                    />
                    <div
                      className="dash-bar dash-bar-matched"
                      style={{ height: `${Math.max(hMatched, d.matched > 0 ? 6 : 2)}%` }}
                    />
                    <div
                      className="dash-bar dash-bar-replied"
                      style={{ height: `${Math.max(hReplied, d.replied > 0 ? 6 : 2)}%` }}
                    />
                  </div>
                  <div className="dash-chart-values tabular">
                    {d.scanned}/{d.matched}/{d.replied}
                  </div>
                  <div className="dash-chart-label">{d.label}</div>
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* Thống kê theo Tài khoản & Theo Nhóm Facebook */}
      <div className="split-2">
        <div className="panel">
          <div className="panel-header">
            <div className="panel-title row-inline-sm">
              <Users size={14} />
              Theo tài khoản ({summary.by_account.length})
            </div>
          </div>
          <div className="panel-body">
            {summary.by_account.length === 0 ? (
              <div className="empty-state">Chưa có dữ liệu tài khoản.</div>
            ) : (
              <div className="dash-table-wrap">
                <table className="dash-table">
                  <thead>
                    <tr>
                      <th>Tài khoản</th>
                      <th className="text-right">Quét</th>
                      <th className="text-right">Khớp</th>
                      <th className="text-right">Đã TL</th>
                      <th className="text-right">Hôm nay</th>
                    </tr>
                  </thead>
                  <tbody>
                    {summary.by_account.map((a) => (
                      <tr key={a.account_id}>
                        <td>
                          <div className="row-inline-sm">
                            <span
                              className="color-dot color-dot-sm"
                              style={{ backgroundColor: a.color }}
                            />
                            <span className="font-medium truncate-text">{a.name}</span>
                          </div>
                        </td>
                        <td className="text-right tabular">{a.scanned}</td>
                        <td className="text-right tabular">{a.matched}</td>
                        <td className="text-right tabular text-success font-medium">
                          {a.replied}
                        </td>
                        <td className="text-right tabular text-secondary">{a.replies_today}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        </div>

        <div className="panel">
          <div className="panel-header">
            <div className="panel-title row-inline-sm">
              <Globe size={14} />
              Theo nhóm Facebook / Nhiệm vụ ({summary.by_group.length})
            </div>
          </div>
          <div className="panel-body">
            {summary.by_group.length === 0 ? (
              <div className="empty-state">Chưa có bài viết nào trong khoảng thời gian này.</div>
            ) : (
              <div className="dash-table-wrap">
                <table className="dash-table">
                  <thead>
                    <tr>
                      <th>Nhóm / Trang</th>
                      <th className="text-right">Quét</th>
                      <th className="text-right">Khớp</th>
                      <th className="text-right">Đã TL</th>
                      <th className="text-right">Chờ</th>
                    </tr>
                  </thead>
                  <tbody>
                    {summary.by_group.map((g) => (
                      <tr key={g.key}>
                        <td>
                          <div className="font-medium truncate-text" title={g.label}>
                            {g.label}
                          </div>
                          <div className="text-xs text-muted truncate-text" title={g.task_name}>
                            {g.task_name}
                          </div>
                        </td>
                        <td className="text-right tabular">{g.scanned}</td>
                        <td className="text-right tabular">
                          {g.matched}
                          <span className="text-xs text-muted"> ({g.match_rate}%)</span>
                        </td>
                        <td className="text-right tabular text-success font-medium">
                          {g.replied}
                        </td>
                        <td className="text-right tabular text-secondary">{g.pending}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        </div>
      </div>

      <TaskQueuePanel
        compact
        tasks={tasks}
        runnerStatus={runnerStatus}
        onStopRunning={onStopRunning}
        onRemoveQueued={onRemoveQueued}
        onClearQueue={onClearQueue}
        onOpenTasks={onOpenTaskQueue}
      />
    </div>
  );
}

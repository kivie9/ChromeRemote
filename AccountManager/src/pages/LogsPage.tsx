import { useMemo, useState } from "react";
import { ArrowDownToLine, Copy, Search, Trash2 } from "lucide-react";
import { LogListView } from "../components/layout/LogListView";
import { CustomSelect } from "../components/ui/CustomSelect";
import { LOG_LEVEL_FILTER_OPTIONS } from "../constants/statusMaps";
import type { IndexedLog, LogLevelFilter, Task } from "../types";
import { normalizeVi } from "../utils/text";

interface LogsPageProps {
  logs: IndexedLog[];
  tasks: Task[];
  onClear: () => void;
  onNotify: (msg: string) => void;
}

export function LogsPage({ logs, tasks, onClear, onNotify }: LogsPageProps) {
  const [levelFilter, setLevelFilter] = useState<LogLevelFilter>("all");
  const [taskFilter, setTaskFilter] = useState<number | "all">("all");
  const [query, setQuery] = useState("");
  const [autoScroll, setAutoScroll] = useState(true);

  const taskNameById = useMemo(() => {
    return new Map<number, string>(tasks.map((t) => [t.id, t.name]));
  }, [tasks]);

  const visibleLogs = useMemo(() => {
    const q = normalizeVi(query.trim());
    return logs.filter((l) => {
      if (levelFilter !== "all" && l.level !== levelFilter) return false;
      if (taskFilter !== "all" && l.task_id !== taskFilter) return false;
      if (q) {
        const taskName = l.task_id !== null ? taskNameById.get(l.task_id) ?? "" : "";
        const hay = normalizeVi(`${l.created_at ?? l.timestamp} ${taskName} ${l.message}`);
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }, [logs, levelFilter, taskFilter, query, taskNameById]);

  const handleCopy = async () => {
    if (visibleLogs.length === 0) {
      onNotify("Không có dòng nhật ký nào để sao chép");
      return;
    }
    const text = visibleLogs
      .map((l) => {
        const ts = l.created_at || l.timestamp;
        const taskName = l.task_id !== null ? taskNameById.get(l.task_id) : undefined;
        return `[${ts}] [${l.level.toUpperCase()}]${taskName ? ` [${taskName}]` : ""} ${l.message}`;
      })
      .join("\n");
    try {
      await navigator.clipboard.writeText(text);
      onNotify(`Đã sao chép ${visibleLogs.length} dòng nhật ký`);
    } catch {
      onNotify("Không thể truy cập clipboard");
    }
  };

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="row-inline flex-wrap">
          <div className="panel-title">
            Lịch sử hoạt động ({visibleLogs.length}
            {visibleLogs.length !== logs.length ? ` / ${logs.length}` : ""})
          </div>
          <div className="row-inline-xs">
            {LOG_LEVEL_FILTER_OPTIONS.map((opt) => (
              <button
                key={opt.key}
                type="button"
                className={`btn btn-xs ${levelFilter === opt.key ? "btn-primary" : ""}`}
                onClick={() => setLevelFilter(opt.key)}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="row-inline-sm flex-wrap">
          {tasks.length > 0 && (
            <div style={{ width: 185 }}>
              <CustomSelect
                compact
                value={taskFilter === "all" ? "all" : String(taskFilter)}
                onChange={(v) => setTaskFilter(v === "all" ? "all" : Number(v))}
                searchPlaceholder="Tìm nhiệm vụ..."
                options={[
                  { value: "all", label: "Tất cả nhiệm vụ" },
                  ...tasks.map((t) => ({
                    value: String(t.id),
                    label: t.name,
                  })),
                ]}
              />
            </div>
          )}
          <div className="row-inline-xs">
            <Search size={13} className="text-muted" />
            <input
              className="input"
              style={{ width: 180, height: 28, fontSize: 12 }}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Tìm trong lịch sử..."
            />
          </div>
          <button
            type="button"
            className={`btn btn-xs ${autoScroll ? "" : "btn-primary"}`}
            onClick={() => setAutoScroll(true)}
            title={
              autoScroll
                ? "Đang tự động cuộn theo log mới nhất"
                : "Bấm để cuộn xuống cuối và bật lại tự cuộn"
            }
          >
            <ArrowDownToLine size={12} />
            {autoScroll ? "Đang tự cuộn" : "Xuống cuối"}
          </button>
          <button
            type="button"
            className="btn btn-xs"
            onClick={handleCopy}
            disabled={visibleLogs.length === 0}
          >
            <Copy size={12} />
            Sao chép
          </button>
          <button
            type="button"
            className="btn btn-xs btn-danger"
            onClick={onClear}
            disabled={logs.length === 0}
          >
            <Trash2 size={12} />
            Xóa lịch sử
          </button>
        </div>
      </div>

      <LogListView
        logs={visibleLogs}
        autoScroll={autoScroll}
        onAutoScrollChange={setAutoScroll}
        className="log-list-full"
        taskNameById={taskNameById}
        emptyText={
          logs.length === 0
            ? "Chưa có lịch sử hoạt động nào được ghi nhận."
            : "Không có dòng lịch sử nào khớp bộ lọc."
        }
      />
    </div>
  );
}

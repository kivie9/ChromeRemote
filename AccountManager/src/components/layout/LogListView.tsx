import { useEffect, useRef } from "react";
import { LOG_AUTO_SCROLL_THRESHOLD_PX } from "../../constants/defaults";
import type { IndexedLog } from "../../types";

interface LogListViewProps {
  logs: IndexedLog[];
  autoScroll: boolean;
  onAutoScrollChange: (next: boolean) => void;
  className?: string;
  emptyText?: string;
  taskNameById?: Map<number, string>;
}

function formatLogTimestamp(log: IndexedLog, todayPrefix: string): string {
  const created = log.created_at ?? "";
  if (created.length >= 19) {
    const datePart = created.slice(0, 10);
    if (datePart !== todayPrefix) {
      return `${created.slice(8, 10)}/${created.slice(5, 7)} ${created.slice(11, 19)}`;
    }
    return created.slice(11, 19);
  }
  return log.timestamp;
}

export function LogListView({
  logs,
  autoScroll,
  onAutoScrollChange,
  className = "log-list",
  emptyText = "Chưa có hoạt động nào.",
  taskNameById,
}: LogListViewProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const programmaticScrollRef = useRef(false);

  const now = new Date();
  const todayPrefix = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(
    now.getDate()
  ).padStart(2, "0")}`;

  useEffect(() => {
    const el = containerRef.current;
    if (!el || !autoScroll) return;
    programmaticScrollRef.current = true;
    el.scrollTop = el.scrollHeight;
    requestAnimationFrame(() => {
      programmaticScrollRef.current = false;
    });
  }, [logs, autoScroll]);

  const handleScroll = () => {
    if (programmaticScrollRef.current) return;
    const el = containerRef.current;
    if (!el) return;
    const distanceFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight;
    const isNearBottom = distanceFromBottom <= LOG_AUTO_SCROLL_THRESHOLD_PX;
    if (isNearBottom !== autoScroll) {
      onAutoScrollChange(isNearBottom);
    }
  };

  return (
    <div ref={containerRef} className={className} onScroll={handleScroll}>
      {logs.length === 0 ? (
        <div className="text-muted">{emptyText}</div>
      ) : (
        logs.map((l) => {
          const taskName =
            taskNameById && l.task_id !== null ? taskNameById.get(l.task_id) : undefined;
          return (
            <div key={l.id} className="log-row">
              <span className="log-time" title={l.created_at || l.timestamp}>
                [{formatLogTimestamp(l, todayPrefix)}]
              </span>
              {taskName && <span className="tag tag-xs tag-neutral shrink-0">{taskName}</span>}
              <span className={`log-${l.level}`}>{l.message}</span>
            </div>
          );
        })
      )}
    </div>
  );
}

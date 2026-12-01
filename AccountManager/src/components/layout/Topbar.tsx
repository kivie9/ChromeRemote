import { Square } from "lucide-react";
import type { RunnerStatus } from "../../types";

interface TopbarProps {
  title: string;
  runnerStatus: RunnerStatus;
  onStopRunning: () => void;
  onOpenTasks: () => void;
}

export function Topbar({ title, runnerStatus, onStopRunning, onOpenTasks }: TopbarProps) {
  const queuedCount = runnerStatus.queued_task_ids?.length ?? 0;

  return (
    <header className="topbar">
      <div className="topbar-title">{title}</div>
      <div className="topbar-actions">
        {(runnerStatus.is_running || queuedCount > 0) && (
          <button
            type="button"
            className="runner-pill runner-pill-btn"
            onClick={onOpenTasks}
            title="Xem danh sách đang chạy và hàng đợi"
          >
            {runnerStatus.is_running ? (
              <>
                <span className="dot-pulse" />
                Đang chạy: {runnerStatus.active_task_name}
                {queuedCount > 0 && ` (+${queuedCount} chờ)`}
              </>
            ) : (
              <>Đang chờ: {queuedCount} nhiệm vụ</>
            )}
          </button>
        )}
        {runnerStatus.is_running && (
          <button
            type="button"
            className="btn btn-xs btn-danger"
            onClick={onStopRunning}
            title="Dừng phiên Chrome đang chạy"
          >
            <Square size={11} /> Dừng
          </button>
        )}
      </div>
    </header>
  );
}

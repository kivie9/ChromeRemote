import { useState } from "react";
import {
  ArrowDownToLine,
  ChevronDown,
  ChevronUp,
  Maximize2,
  Minimize2,
  PanelBottomOpen,
  Terminal,
  Trash2,
} from "lucide-react";
import { LOG_DRAWER_MODE } from "../../constants/statusMaps";
import type { IndexedLog, LogDrawerMode } from "../../types";
import { LogListView } from "./LogListView";

interface LogDrawerProps {
  logs: IndexedLog[];
  mode: LogDrawerMode;
  onModeChange: (mode: LogDrawerMode) => void;
  onClear: () => void;
  onOpenFullTab: () => void;
}

export function LogDrawer({
  logs,
  mode,
  onModeChange,
  onClear,
  onOpenFullTab,
}: LogDrawerProps) {
  const [autoScroll, setAutoScroll] = useState(true);
  const isOpen = mode !== LOG_DRAWER_MODE.COLLAPSED;
  const isExpanded = mode === LOG_DRAWER_MODE.EXPANDED;

  const toggleOpen = () => {
    onModeChange(isOpen ? LOG_DRAWER_MODE.COLLAPSED : LOG_DRAWER_MODE.NORMAL);
  };

  const toggleExpand = () => {
    onModeChange(isExpanded ? LOG_DRAWER_MODE.NORMAL : LOG_DRAWER_MODE.EXPANDED);
  };

  return (
    <div className="log-drawer">
      <div
        className="log-drawer-header"
        role="button"
        tabIndex={0}
        onClick={toggleOpen}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            toggleOpen();
          }
        }}
        aria-expanded={isOpen}
      >
        <span className="row-inline-sm">
          <Terminal size={13} />
          Nhật ký hoạt động ({logs.length})
        </span>

        <div className="row-inline-xs" onClick={(e) => e.stopPropagation()}>
          {isOpen && (
            <>
              <button
                type="button"
                className={`btn btn-xs ${autoScroll ? "btn-ghost" : "btn-primary"}`}
                onClick={() => setAutoScroll(true)}
                title={
                  autoScroll
                    ? "Đang tự động cuộn theo log mới nhất"
                    : "Bấm để cuộn xuống log mới nhất và bật lại tự cuộn"
                }
              >
                <ArrowDownToLine size={12} />
                {autoScroll ? "Tự cuộn" : "Xuống cuối"}
              </button>

              {logs.length > 0 && (
                <button
                  type="button"
                  className="btn btn-xs btn-ghost"
                  onClick={onClear}
                  title="Xóa nhật ký hiện tại"
                >
                  <Trash2 size={12} />
                </button>
              )}

              <button
                type="button"
                className="btn btn-xs btn-ghost"
                onClick={toggleExpand}
                title={isExpanded ? "Thu về kích thước vừa" : "Mở rộng khung nhật ký"}
              >
                {isExpanded ? <Minimize2 size={12} /> : <PanelBottomOpen size={12} />}
                {isExpanded ? "Vừa" : "Mở rộng"}
              </button>
            </>
          )}

          <button
            type="button"
            className="btn btn-xs btn-ghost"
            onClick={onOpenFullTab}
            title="Mở trang Nhật ký toàn màn hình"
          >
            <Maximize2 size={12} />
            Toàn màn hình
          </button>

          <button
            type="button"
            className="btn btn-xs btn-ghost"
            onClick={toggleOpen}
            title={isOpen ? "Thu gọn nhật ký" : "Mở nhật ký"}
          >
            {isOpen ? <ChevronDown size={14} /> : <ChevronUp size={14} />}
          </button>
        </div>
      </div>

      {isOpen && (
        <LogListView
          logs={logs}
          autoScroll={autoScroll}
          onAutoScrollChange={setAutoScroll}
          className={isExpanded ? "log-list log-list-expanded" : "log-list"}
        />
      )}
    </div>
  );
}

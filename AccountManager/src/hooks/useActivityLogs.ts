import { useCallback, useEffect, useRef, useState } from "react";
import { MAX_LOG_ENTRIES } from "../constants/defaults";
import { api } from "../lib/api";
import type { IndexedLog } from "../types";
import { useTauriEvent } from "./useTauriEvent";

export function useActivityLogs(onNewLog?: () => void) {
  const [logs, setLogs] = useState<IndexedLog[]>([]);
  const fallbackIdRef = useRef(-1);
  const onNewLogRef = useRef(onNewLog);
  onNewLogRef.current = onNewLog;

  useEffect(() => {
    let active = true;
    api
      .listActivityLogs(MAX_LOG_ENTRIES)
      .then((rows) => {
        if (!active || rows.length === 0) return;
        const loaded: IndexedLog[] = rows.map((r) => ({
          ...r,
          id: r.id && r.id > 0 ? r.id : fallbackIdRef.current--,
        }));
        setLogs((prev) => {
          if (prev.length === 0) return loaded;
          const seenIds = new Set(loaded.map((l) => l.id));
          const merged = [...loaded, ...prev.filter((l) => !seenIds.has(l.id))];
          return merged.slice(-MAX_LOG_ENTRIES);
        });
      })
      .catch(() => {
        // Bỏ qua lỗi đọc lịch sử lúc khởi động
      });
    return () => {
      active = false;
    };
  }, []);

  useTauriEvent(api.onTaskLog, (ev) => {
    const id = ev.id && ev.id > 0 ? ev.id : fallbackIdRef.current--;
    const entry: IndexedLog = { ...ev, id };
    setLogs((prev) => {
      if (prev.some((l) => l.id === id)) return prev;
      return [...prev.slice(-(MAX_LOG_ENTRIES - 1)), entry];
    });
    onNewLogRef.current?.();
  });

  const clearLogs = useCallback(() => {
    setLogs([]);
    void api.clearActivityLogs().catch(() => {
      // ignore clear error
    });
  }, []);

  return { logs, clearLogs };
}

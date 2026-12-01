import { useEffect, useRef } from "react";
import type { UnlistenFn } from "@tauri-apps/api/event";

/**
 * Đăng ký Tauri event listener an toàn với React StrictMode và unmount cleanup.
 */
export function useTauriEvent<A extends unknown[]>(
  subscribe: (cb: (...args: A) => void) => Promise<UnlistenFn>,
  handler: (...args: A) => void
): void {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let cancelled = false;
    let unlisten: UnlistenFn | undefined;

    subscribe((...args) => handlerRef.current(...args)).then((fn) => {
      if (cancelled) {
        fn();
      } else {
        unlisten = fn;
      }
    });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [subscribe]);
}

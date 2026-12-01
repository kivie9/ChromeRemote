import { useEffect, useState } from "react";

/**
 * State đồng bộ an toàn với `localStorage`, kèm kiểm tra hợp lệ khi đọc.
 */
export function usePersistedState<T extends string>(
  storageKey: string,
  fallback: T,
  validValues?: ReadonlyArray<T>
): [T, React.Dispatch<React.SetStateAction<T>>] {
  const [value, setValue] = useState<T>(() => {
    try {
      const saved = window.localStorage.getItem(storageKey);
      if (saved && (!validValues || (validValues as ReadonlyArray<string>).includes(saved))) {
        return saved as T;
      }
    } catch {
      // ignore storage errors
    }
    return fallback;
  });

  useEffect(() => {
    try {
      window.localStorage.setItem(storageKey, value);
    } catch {
      // ignore storage errors
    }
  }, [storageKey, value]);

  return [value, setValue];
}

/**
 * State đồng bộ JSON an toàn với `localStorage` cho mảng / object.
 */
export function usePersistedJsonState<T>(
  storageKey: string,
  fallback: T,
  validate?: (parsed: unknown) => parsed is T
): [T, React.Dispatch<React.SetStateAction<T>>] {
  const [value, setValue] = useState<T>(() => {
    try {
      const raw = window.localStorage.getItem(storageKey);
      if (raw) {
        const parsed: unknown = JSON.parse(raw);
        if (!validate || validate(parsed)) {
          return parsed as T;
        }
      }
    } catch {
      // ignore storage or JSON errors
    }
    return fallback;
  });

  useEffect(() => {
    try {
      window.localStorage.setItem(storageKey, JSON.stringify(value));
    } catch {
      // ignore storage errors
    }
  }, [storageKey, value]);

  return [value, setValue];
}

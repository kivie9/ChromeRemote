import { useEffect, useState } from "react";
import { THEME_MODE } from "../constants/statusMaps";
import type { ThemeMode } from "../types";

const DARK_MEDIA_QUERY = "(prefers-color-scheme: dark)";
const THEME_ATTR = "data-theme";

function getSystemTheme(): "light" | "dark" {
  return window.matchMedia(DARK_MEDIA_QUERY).matches ? THEME_MODE.DARK : THEME_MODE.LIGHT;
}

export function useTheme(mode: ThemeMode): "light" | "dark" {
  const [resolved, setResolved] = useState<"light" | "dark">(() =>
    mode === THEME_MODE.SYSTEM ? getSystemTheme() : mode
  );

  useEffect(() => {
    const update = () => {
      const next = mode === THEME_MODE.SYSTEM ? getSystemTheme() : mode;
      setResolved(next);
      document.documentElement.setAttribute(THEME_ATTR, next);
    };

    update();
    if (mode !== THEME_MODE.SYSTEM) return;

    const mq = window.matchMedia(DARK_MEDIA_QUERY);
    mq.addEventListener("change", update);
    return () => mq.removeEventListener("change", update);
  }, [mode]);

  return resolved;
}

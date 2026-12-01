import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { HelpCircle } from "lucide-react";

interface HelpTipProps {
  text: string;
}

const TOOLTIP_SHOW_DELAY_MS = 80;
const TOOLTIP_MAX_WIDTH = 260;
const VIEWPORT_PADDING = 10;

export function HelpTip({ text }: HelpTipProps) {
  const triggerRef = useRef<HTMLSpanElement | null>(null);
  const timerRef = useRef<number | null>(null);
  const [open, setOpen] = useState(false);
  const [pos, setPos] = useState<{ top: number; left: number; below: boolean }>({
    top: 0,
    left: 0,
    below: false,
  });

  const updatePosition = () => {
    const el = triggerRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const below = rect.top < 80;
    const rawLeft = rect.left + rect.width / 2;
    const half = TOOLTIP_MAX_WIDTH / 2;
    const clampedLeft = Math.max(
      VIEWPORT_PADDING + half,
      Math.min(window.innerWidth - VIEWPORT_PADDING - half, rawLeft)
    );
    setPos({
      top: below ? rect.bottom + 8 : rect.top - 8,
      left: clampedLeft,
      below,
    });
  };

  const handleEnter = () => {
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => {
      updatePosition();
      setOpen(true);
    }, TOOLTIP_SHOW_DELAY_MS);
  };

  const handleLeave = () => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    setOpen(false);
  };

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    };
  }, []);

  return (
    <>
      <span
        ref={triggerRef}
        className="help-tip"
        tabIndex={0}
        aria-label={text}
        onMouseEnter={handleEnter}
        onMouseLeave={handleLeave}
        onFocus={handleEnter}
        onBlur={handleLeave}
      >
        <HelpCircle size={13} />
      </span>

      {open &&
        createPortal(
          <div
            className={`custom-tooltip ${pos.below ? "custom-tooltip-below" : "custom-tooltip-above"}`}
            role="tooltip"
            style={{ top: pos.top, left: pos.left, maxWidth: TOOLTIP_MAX_WIDTH }}
          >
            {text}
          </div>,
          document.body
        )}
    </>
  );
}

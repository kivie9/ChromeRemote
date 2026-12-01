import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Check, ChevronDown, Search, X } from "lucide-react";
import { normalizeVi } from "../../utils/text";

export interface SelectOption {
  value: string;
  label: string;
  group?: string;
  colorDot?: string;
  meta?: string;
  disabled?: boolean;
}

interface CustomSelectProps {
  value: string;
  options: ReadonlyArray<SelectOption>;
  onChange: (value: string) => void;
  placeholder?: string;
  searchable?: boolean | "auto";
  searchPlaceholder?: string;
  disabled?: boolean;
  className?: string;
  compact?: boolean;
  title?: string;
}

const AUTO_SEARCH_THRESHOLD = 6;
const MENU_MAX_HEIGHT = 270;
const VIEWPORT_GAP = 8;

export function CustomSelect({
  value,
  options,
  onChange,
  placeholder = "Chọn...",
  searchable = "auto",
  searchPlaceholder = "Tìm nhanh...",
  disabled = false,
  className = "",
  compact = false,
  title,
}: CustomSelectProps) {
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const searchInputRef = useRef<HTMLInputElement | null>(null);

  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [highlightIdx, setHighlightIdx] = useState(-1);
  const [menuStyle, setMenuStyle] = useState<{
    top: number;
    left: number;
    width: number;
    maxHeight: number;
  }>({ top: 0, left: 0, width: 220, maxHeight: MENU_MAX_HEIGHT });

  const showSearch =
    searchable === true || (searchable === "auto" && options.length >= AUTO_SEARCH_THRESHOLD);

  const selectedOption = useMemo(
    () => options.find((o) => o.value === value) ?? null,
    [options, value]
  );

  const filteredOptions = useMemo(() => {
    const q = normalizeVi(query.trim());
    if (!q) return options;
    return options.filter((o) =>
      normalizeVi(`${o.label} ${o.group ?? ""} ${o.meta ?? ""}`).includes(q)
    );
  }, [options, query]);

  // Nhóm option giữ nguyên thứ tự xuất hiện
  const groupedRenderList = useMemo(() => {
    const groups: Array<{ group: string | null; items: Array<{ opt: SelectOption; flatIdx: number }> }> = [];
    const groupMap = new Map<string, number>();

    filteredOptions.forEach((opt, flatIdx) => {
      const gKey = opt.group ?? "__ungrouped__";
      let gIdx = groupMap.get(gKey);
      if (gIdx === undefined) {
        gIdx = groups.length;
        groupMap.set(gKey, gIdx);
        groups.push({ group: opt.group ?? null, items: [] });
      }
      groups[gIdx].items.push({ opt, flatIdx });
    });
    return groups;
  }, [filteredOptions]);

  const updateMenuPosition = () => {
    const el = triggerRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const spaceBelow = window.innerHeight - rect.bottom - VIEWPORT_GAP;
    const spaceAbove = rect.top - VIEWPORT_GAP;
    const openUpward = spaceBelow < 180 && spaceAbove > spaceBelow;
    const maxHeight = Math.max(
      120,
      Math.min(MENU_MAX_HEIGHT, openUpward ? spaceAbove - 6 : spaceBelow - 6)
    );
    const width = Math.max(rect.width, 180);
    const clampedLeft = Math.max(
      VIEWPORT_GAP,
      Math.min(window.innerWidth - VIEWPORT_GAP - width, rect.left)
    );
    const estimatedHeight = Math.min(
      maxHeight,
      filteredOptions.length * 34 + (showSearch ? 46 : 12) + 16
    );
    const top = openUpward
      ? Math.max(VIEWPORT_GAP, rect.top - estimatedHeight - 4)
      : rect.bottom + 4;

    setMenuStyle({ top, left: clampedLeft, width, maxHeight });
  };

  useLayoutEffect(() => {
    if (!open) return;
    updateMenuPosition();
  }, [open, filteredOptions.length, showSearch]);

  useEffect(() => {
    if (!open) return;
    const onPointerDown = (e: MouseEvent) => {
      const target = e.target as Node;
      if (
        triggerRef.current?.contains(target) ||
        menuRef.current?.contains(target)
      ) {
        return;
      }
      setOpen(false);
    };
    const onResizeOrScroll = (e: Event) => {
      if (menuRef.current && e.target instanceof Node && menuRef.current.contains(e.target)) {
        return;
      }
      updateMenuPosition();
    };
    window.addEventListener("mousedown", onPointerDown);
    window.addEventListener("resize", onResizeOrScroll);
    window.addEventListener("scroll", onResizeOrScroll, true);
    return () => {
      window.removeEventListener("mousedown", onPointerDown);
      window.removeEventListener("resize", onResizeOrScroll);
      window.removeEventListener("scroll", onResizeOrScroll, true);
    };
  }, [open]);

  useEffect(() => {
    if (open) {
      setQuery("");
      const idx = options.findIndex((o) => o.value === value);
      setHighlightIdx(idx >= 0 ? idx : 0);
      if (showSearch) {
        requestAnimationFrame(() => searchInputRef.current?.focus());
      }
    }
  }, [open, showSearch, options, value]);

  const handleSelect = (opt: SelectOption) => {
    if (opt.disabled) return;
    onChange(opt.value);
    setOpen(false);
    triggerRef.current?.focus();
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (!open) {
      if (e.key === "ArrowDown" || e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        if (!disabled) setOpen(true);
      }
      return;
    }
    if (e.key === "Escape") {
      e.preventDefault();
      setOpen(false);
      triggerRef.current?.focus();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      setHighlightIdx((prev) =>
        filteredOptions.length === 0 ? -1 : (prev + 1) % filteredOptions.length
      );
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setHighlightIdx((prev) =>
        filteredOptions.length === 0
          ? -1
          : (prev - 1 + filteredOptions.length) % filteredOptions.length
      );
    } else if (e.key === "Enter") {
      e.preventDefault();
      const target = filteredOptions[highlightIdx];
      if (target) handleSelect(target);
    }
  };

  return (
    <>
      <button
        ref={triggerRef}
        type="button"
        disabled={disabled}
        title={title ?? selectedOption?.label}
        aria-haspopup="listbox"
        aria-expanded={open}
        className={`cselect-trigger ${compact ? "cselect-compact" : ""} ${
          open ? "cselect-open" : ""
        } ${className}`}
        onClick={() => !disabled && setOpen((v) => !v)}
        onKeyDown={handleKeyDown}
      >
        <span className="cselect-value">
          {selectedOption?.colorDot && (
            <span
              className="color-dot color-dot-sm shrink-0"
              style={{ backgroundColor: selectedOption.colorDot }}
            />
          )}
          <span className={selectedOption ? "truncate-text" : "truncate-text text-muted"}>
            {selectedOption ? selectedOption.label : placeholder}
          </span>
        </span>
        <ChevronDown size={13} className={`cselect-chevron ${open ? "cselect-chevron-open" : ""}`} />
      </button>

      {open &&
        createPortal(
          <div
            ref={menuRef}
            className="cselect-menu"
            role="listbox"
            style={{
              top: menuStyle.top,
              left: menuStyle.left,
              width: menuStyle.width,
            }}
            onKeyDown={handleKeyDown}
          >
            {showSearch && (
              <div className="cselect-search-wrap">
                <Search size={13} className="text-muted shrink-0" />
                <input
                  ref={searchInputRef}
                  type="text"
                  className="cselect-search-input"
                  value={query}
                  onChange={(e) => {
                    setQuery(e.target.value);
                    setHighlightIdx(0);
                  }}
                  placeholder={searchPlaceholder}
                />
                {query && (
                  <button
                    type="button"
                    className="cselect-search-clear"
                    onClick={() => {
                      setQuery("");
                      searchInputRef.current?.focus();
                    }}
                  >
                    <X size={12} />
                  </button>
                )}
              </div>
            )}

            <div
              className="cselect-options"
              style={{ maxHeight: menuStyle.maxHeight - (showSearch ? 44 : 8) }}
            >
              {filteredOptions.length === 0 ? (
                <div className="cselect-empty">Không tìm thấy kết quả phù hợp</div>
              ) : (
                groupedRenderList.map((g, gIdx) => (
                  <div key={g.group ?? `g-${gIdx}`} className="cselect-group">
                    {g.group && <div className="cselect-group-label">{g.group}</div>}
                    {g.items.map(({ opt, flatIdx }) => {
                      const isSelected = opt.value === value;
                      const isHighlighted = flatIdx === highlightIdx;
                      return (
                        <button
                          key={`${opt.value}-${flatIdx}`}
                          type="button"
                          role="option"
                          aria-selected={isSelected}
                          disabled={opt.disabled}
                          className={`cselect-option ${isSelected ? "cselect-option-selected" : ""} ${
                            isHighlighted ? "cselect-option-active" : ""
                          }`}
                          onMouseEnter={() => setHighlightIdx(flatIdx)}
                          onClick={() => handleSelect(opt)}
                        >
                          <span className="cselect-option-main">
                            {opt.colorDot && (
                              <span
                                className="color-dot color-dot-sm shrink-0"
                                style={{ backgroundColor: opt.colorDot }}
                              />
                            )}
                            <span className="truncate-text">{opt.label}</span>
                          </span>
                          <span className="cselect-option-right">
                            {opt.meta && <span className="cselect-option-meta">{opt.meta}</span>}
                            {isSelected && <Check size={13} className="cselect-check" />}
                          </span>
                        </button>
                      );
                    })}
                  </div>
                ))
              )}
            </div>
          </div>,
          document.body
        )}
    </>
  );
}

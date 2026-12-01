import { useMemo, useRef, useState } from "react";
import { Plus, Trash2, UserCheck, UserX, Users, X } from "lucide-react";
import { TASK_LIMITS } from "../../constants/defaults";
import { AUTHOR_FILTER_MODE } from "../../constants/statusMaps";
import type { AuthorFilterMode, AuthorSuggestion } from "../../types";
import { normalizeVi } from "../../utils/text";
import { HelpTip } from "../ui/HelpTip";

interface AuthorFilterPickerProps {
  mode: AuthorFilterMode;
  names: string[];
  suggestions: AuthorSuggestion[];
  onModeChange: (mode: AuthorFilterMode) => void;
  onNamesChange: (names: string[]) => void;
  onDeleteSavedAuthor?: (name: string) => void;
}

const MODE_OPTIONS: ReadonlyArray<{
  key: AuthorFilterMode;
  label: string;
}> = [
  { key: AUTHOR_FILTER_MODE.ALL, label: "Tất cả tác giả" },
  { key: AUTHOR_FILTER_MODE.INCLUDE, label: "Chỉ lấy tác giả chọn" },
  { key: AUTHOR_FILTER_MODE.EXCLUDE, label: "Loại trừ tác giả chọn" },
];

function formatSuggestionSource(s: AuthorSuggestion): string {
  if (s.source === "both") {
    return `Đã lưu • ${s.post_count} bài`;
  }
  if (s.source === "saved") {
    return "Đã lưu";
  }
  return `Từ bài cào (${s.post_count})`;
}

export function AuthorFilterPicker({
  mode,
  names,
  suggestions,
  onModeChange,
  onNamesChange,
  onDeleteSavedAuthor,
}: AuthorFilterPickerProps) {
  const [inputValue, setInputValue] = useState("");
  const [dropdownOpen, setDropdownOpen] = useState(false);
  const [highlightIdx, setHighlightIdx] = useState(-1);
  const wrapRef = useRef<HTMLDivElement>(null);

  const selectedKeys = useMemo(() => {
    const set = new Set<string>();
    for (const n of names) {
      const k = normalizeVi(n);
      if (k) set.add(k);
    }
    return set;
  }, [names]);

  const filteredSuggestions = useMemo(() => {
    const query = normalizeVi(inputValue);
    return suggestions
      .filter((s) => {
        const key = normalizeVi(s.name);
        if (!key || selectedKeys.has(key)) return false;
        if (!query) return true;
        return key.includes(query);
      })
      .slice(0, TASK_LIMITS.AUTHOR_SUGGESTIONS_MAX);
  }, [suggestions, selectedKeys, inputValue]);

  const addNamesFromText = (raw: string) => {
    const parts = raw
      .split(/[\n,;]+/)
      .map((s) => s.trim())
      .filter(Boolean);
    if (parts.length === 0) return;

    const next = [...names];
    const seen = new Set(selectedKeys);
    let changed = false;
    for (const p of parts) {
      const k = normalizeVi(p);
      if (k && !seen.has(k)) {
        seen.add(k);
        next.push(p);
        changed = true;
      }
    }
    if (changed) {
      onNamesChange(next);
    }
    setInputValue("");
    setHighlightIdx(-1);
  };

  const removeName = (idx: number) => {
    onNamesChange(names.filter((_, i) => i !== idx));
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "ArrowDown") {
      if (!dropdownOpen) {
        setDropdownOpen(true);
        setHighlightIdx(0);
      } else if (filteredSuggestions.length > 0) {
        setHighlightIdx((prev) => (prev + 1) % filteredSuggestions.length);
      }
      e.preventDefault();
    } else if (e.key === "ArrowUp") {
      if (dropdownOpen && filteredSuggestions.length > 0) {
        setHighlightIdx((prev) =>
          prev <= 0 ? filteredSuggestions.length - 1 : prev - 1
        );
        e.preventDefault();
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (
        dropdownOpen &&
        highlightIdx >= 0 &&
        highlightIdx < filteredSuggestions.length
      ) {
        addNamesFromText(filteredSuggestions[highlightIdx].name);
      } else if (inputValue.trim()) {
        addNamesFromText(inputValue);
      }
    } else if (e.key === "Escape") {
      setDropdownOpen(false);
      setHighlightIdx(-1);
    }
  };

  const handleBlur = (e: React.FocusEvent<HTMLDivElement>) => {
    if (wrapRef.current && wrapRef.current.contains(e.relatedTarget as Node)) {
      return;
    }
    setDropdownOpen(false);
    setHighlightIdx(-1);
  };

  const chipClass = mode === "exclude" ? "author-chip author-chip-danger" : "author-chip author-chip-accent";

  return (
    <div className="field full">
      <label>
        Lọc theo tác giả bài viết
        <HelpTip text="Dùng 'Loại trừ' để bỏ qua bài của chính bạn hoặc Admin nhóm; dùng 'Chỉ lấy' nếu chỉ muốn theo dõi vài người cụ thể." />
      </label>

      <div className="segmented-control author-mode-control">
        {MODE_OPTIONS.map((opt) => (
          <button
            key={opt.key}
            type="button"
            className={`segmented-btn ${mode === opt.key ? "active" : ""}`}
            onClick={() => onModeChange(opt.key)}
          >
            {opt.key === "all" && <Users size={12} />}
            {opt.key === "include" && <UserCheck size={12} />}
            {opt.key === "exclude" && <UserX size={12} />}
            {opt.label}
          </button>
        ))}
      </div>

      {mode !== "all" && (
        <div className="author-filter-box" ref={wrapRef} onBlur={handleBlur}>
          {names.length > 0 && (
            <div className="author-chips">
              {names.map((author, idx) => (
                <span key={`${author}-${idx}`} className={chipClass}>
                  <span>{author}</span>
                  <button
                    type="button"
                    className="author-chip-remove"
                    onClick={() => removeName(idx)}
                    title={`Xóa "${author}"`}
                  >
                    <X size={11} />
                  </button>
                </span>
              ))}
            </div>
          )}

          <div className="author-input-row">
            <div className="author-input-wrap">
              <input
                type="text"
                className="input"
                value={inputValue}
                onFocus={() => setDropdownOpen(true)}
                onChange={(e) => {
                  setInputValue(e.target.value);
                  setDropdownOpen(true);
                  setHighlightIdx(-1);
                }}
                onKeyDown={handleKeyDown}
                placeholder={
                  mode === "include"
                    ? "Nhập tên tác giả cần lấy bài hoặc chọn từ gợi ý..."
                    : "Nhập tên tác giả muốn loại trừ hoặc chọn từ gợi ý..."
                }
              />

              {dropdownOpen && filteredSuggestions.length > 0 && (
                <div className="author-suggestions" role="listbox">
                  {filteredSuggestions.map((s, idx) => (
                    <div
                      key={s.name}
                      role="option"
                      aria-selected={idx === highlightIdx}
                      className={`author-suggestion-item ${
                        idx === highlightIdx ? "highlighted" : ""
                      }`}
                      onMouseDown={(e) => {
                        e.preventDefault();
                        addNamesFromText(s.name);
                      }}
                    >
                      <span className="author-suggestion-name">{s.name}</span>
                      <span className="author-suggestion-right">
                        <span
                          className={`author-suggestion-badge ${
                            s.source === "scraped" ? "scraped" : "saved"
                          }`}
                        >
                          {formatSuggestionSource(s)}
                        </span>
                        {onDeleteSavedAuthor &&
                          (s.source === "saved" || s.source === "both") && (
                            <button
                              type="button"
                              className="author-suggestion-del"
                              title="Xóa khỏi danh sách gợi ý đã lưu"
                              onMouseDown={(e) => {
                                e.preventDefault();
                                e.stopPropagation();
                                onDeleteSavedAuthor(s.name);
                              }}
                            >
                              <Trash2 size={11} />
                            </button>
                          )}
                      </span>
                    </div>
                  ))}
                </div>
              )}
            </div>

            <button
              type="button"
              className="btn"
              onClick={() => addNamesFromText(inputValue)}
              disabled={!inputValue.trim()}
            >
              <Plus size={13} />
              Thêm
            </button>
          </div>

          <div className="text-xs text-muted">
            So khớp không phân biệt hoa thường &amp; dấu tiếng Việt (hỗ trợ dán nhiều tên cách nhau
            bằng dấu phẩy). Tên đã nhập sẽ tự động lưu để gợi ý cho các lần sau.
          </div>
        </div>
      )}
    </div>
  );
}

import { useMemo, useState } from "react";
import { BookmarkPlus, Check, Trash2, X } from "lucide-react";
import { BUILTIN_PROMPT_TEMPLATES } from "../../constants/promptTemplates";
import type { PromptTemplatesController } from "../../hooks/usePromptTemplates";
import { CustomSelect } from "../ui/CustomSelect";

interface RulePromptPickerProps {
  value: string;
  onChange: (nextPrompt: string) => void;
  templates: PromptTemplatesController;
  onNotify?: (msg: string) => void;
}

export function RulePromptPicker({
  value,
  onChange,
  templates,
  onNotify,
}: RulePromptPickerProps) {
  const { customTemplates, allTemplates, addTemplate, deleteTemplate } = templates;
  const [savingNew, setSavingNew] = useState(false);
  const [newName, setNewName] = useState("");

  const matchedTemplate = useMemo(() => {
    const trimmed = value.trim();
    if (!trimmed) return null;
    return allTemplates.find((t) => t.prompt.trim() === trimmed) ?? null;
  }, [allTemplates, value]);

  const handleSelect = (id: string) => {
    if (!id) return;
    const found = allTemplates.find((t) => t.id === id);
    if (found) {
      onChange(found.prompt);
    }
  };

  const handleStartSave = () => {
    if (!value.trim()) {
      onNotify?.("Vui lòng nhập nội dung prompt trước khi lưu làm mẫu");
      return;
    }
    setNewName("");
    setSavingNew(true);
  };

  const handleConfirmSave = () => {
    const trimmedName = newName.trim();
    const trimmedPrompt = value.trim();
    if (!trimmedName) {
      onNotify?.("Vui lòng nhập tên cho prompt mẫu");
      return;
    }
    if (!trimmedPrompt) {
      onNotify?.("Nội dung prompt đang trống");
      return;
    }
    addTemplate(trimmedName, trimmedPrompt);
    setSavingNew(false);
    setNewName("");
    onNotify?.(`Đã lưu prompt mẫu "${trimmedName}"`);
  };

  const handleDeleteCustom = () => {
    if (!matchedTemplate || matchedTemplate.builtin) return;
    const deletedName = matchedTemplate.name;
    deleteTemplate(matchedTemplate.id);
    onNotify?.(`Đã xóa prompt mẫu "${deletedName}"`);
  };

  return (
    <div className="field">
      <div className="row-between">
        <label>Tiêu chí để AI nhận diện (viết tự nhiên bằng tiếng Việt)</label>
        {!savingNew && (
          <button
            type="button"
            className="btn btn-xs"
            onClick={handleStartSave}
            title="Lưu nội dung prompt hiện tại vào danh sách Prompt của tôi"
          >
            <BookmarkPlus size={12} />
            Lưu làm mẫu riêng
          </button>
        )}
      </div>

      <div className="row-inline-sm">
        <div className="flex-1 min-w-0">
          <CustomSelect
            value={matchedTemplate?.id ?? ""}
            onChange={handleSelect}
            placeholder="Chọn prompt mẫu (hoặc tự viết bên dưới)..."
            searchPlaceholder="Tìm prompt mẫu..."
            options={[
              ...customTemplates.map((t) => ({
                value: t.id,
                label: t.name,
                group: "Prompt của tôi",
              })),
              ...BUILTIN_PROMPT_TEMPLATES.map((t) => ({
                value: t.id,
                label: t.name,
                group: "Prompt mẫu có sẵn",
              })),
            ]}
          />
        </div>

        {matchedTemplate && !matchedTemplate.builtin && (
          <button
            type="button"
            className="btn btn-xs btn-danger shrink-0"
            onClick={handleDeleteCustom}
            title={`Xóa prompt mẫu "${matchedTemplate.name}"`}
          >
            <Trash2 size={12} />
            Xóa mẫu
          </button>
        )}
      </div>

      {savingNew && (
        <div className="row-inline-sm mt-1">
          <input
            className="input flex-1"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                handleConfirmSave();
              } else if (e.key === "Escape") {
                setSavingNew(false);
              }
            }}
            placeholder="Đặt tên prompt mẫu (VD: Hỏi học AWS, Săn khách thiết kế...)"
            autoFocus
          />
          <button
            type="button"
            className="btn btn-xs btn-primary shrink-0"
            onClick={handleConfirmSave}
          >
            <Check size={12} />
            Lưu
          </button>
          <button
            type="button"
            className="btn btn-xs shrink-0"
            onClick={() => setSavingNew(false)}
          >
            <X size={12} />
            Hủy
          </button>
        </div>
      )}

      <textarea
        className="textarea mt-1"
        rows={3}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder="Chọn 1 prompt mẫu ở trên hoặc tự nhập tiêu chí bạn muốn AI đánh giá..."
      />
    </div>
  );
}

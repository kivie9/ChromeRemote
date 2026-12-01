import { useState } from "react";
import { ChevronDown, ChevronRight, Copy, Pencil, Plus, Trash2 } from "lucide-react";
import {
  BUILTIN_PROMPT_TEMPLATES,
  type PromptTemplate,
} from "../../constants/promptTemplates";
import type { PromptTemplatesController } from "../../hooks/usePromptTemplates";
import { ConfirmDialog } from "../ui/ConfirmDialog";
import { Modal } from "../ui/Modal";

interface PromptTemplatesPanelProps {
  templates: PromptTemplatesController;
  onNotify: (msg: string) => void;
}

interface PromptFormState {
  id: string | null;
  name: string;
  prompt: string;
}

const EMPTY_FORM: PromptFormState = {
  id: null,
  name: "",
  prompt: "",
};

export function PromptTemplatesPanel({ templates, onNotify }: PromptTemplatesPanelProps) {
  const [modalOpen, setModalOpen] = useState(false);
  const [form, setForm] = useState<PromptFormState>(EMPTY_FORM);
  const [deleting, setDeleting] = useState<PromptTemplate | null>(null);
  const [showBuiltins, setShowBuiltins] = useState(false);

  const openCreate = () => {
    setForm(EMPTY_FORM);
    setModalOpen(true);
  };

  const openEdit = (t: PromptTemplate) => {
    setForm({ id: t.id, name: t.name, prompt: t.prompt });
    setModalOpen(true);
  };

  const openDuplicate = (t: PromptTemplate) => {
    setForm({ id: null, name: `${t.name} (bản sao)`, prompt: t.prompt });
    setModalOpen(true);
  };

  const handleSave = () => {
    if (!form.name.trim()) {
      onNotify("Vui lòng nhập tên prompt mẫu");
      return;
    }
    if (!form.prompt.trim()) {
      onNotify("Vui lòng nhập nội dung tiêu chí AI");
      return;
    }
    if (form.id) {
      templates.updateTemplate(form.id, form.name, form.prompt);
      onNotify(`Đã cập nhật prompt mẫu "${form.name.trim()}"`);
    } else {
      templates.addTemplate(form.name, form.prompt);
      onNotify(`Đã thêm prompt mẫu "${form.name.trim()}"`);
    }
    setModalOpen(false);
  };

  const handleConfirmDelete = () => {
    if (!deleting) return;
    const { id, name } = deleting;
    setDeleting(null);
    templates.deleteTemplate(id);
    onNotify(`Đã xóa prompt mẫu "${name}"`);
  };

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="panel-title">
          Thư viện Prompt mẫu ({templates.customTemplates.length} riêng ·{" "}
          {BUILTIN_PROMPT_TEMPLATES.length} có sẵn)
        </div>
        <button type="button" className="btn btn-sm btn-primary" onClick={openCreate}>
          <Plus size={13} />
          Thêm prompt mẫu
        </button>
      </div>

      <div className="panel-body stack-md">
        <div className="stack-sm">
          <div className="text-xs font-semibold text-secondary">
            Prompt của tôi ({templates.customTemplates.length})
          </div>
          {templates.customTemplates.length === 0 ? (
            <div className="text-xs text-muted">
              Chưa có prompt riêng nào. Bấm <b>Thêm prompt mẫu</b> hoặc nhân bản từ mẫu có sẵn bên
              dưới.
            </div>
          ) : (
            templates.customTemplates.map((t) => (
              <div key={t.id} className="card">
                <div className="row-between">
                  <div className="row-inline-sm">
                    <span className="font-semibold text-sm">{t.name}</span>
                    <span className="tag tag-accent">Tự tạo</span>
                  </div>
                  <div className="row-inline-xs">
                    <button
                      type="button"
                      className="btn btn-xs btn-ghost"
                      onClick={() => openEdit(t)}
                      title="Sửa prompt mẫu"
                    >
                      <Pencil size={12} />
                    </button>
                    <button
                      type="button"
                      className="btn btn-xs btn-ghost"
                      onClick={() => setDeleting(t)}
                      title="Xóa prompt mẫu"
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                </div>
                <div className="rule-prompt-box">{t.prompt}</div>
              </div>
            ))
          )}
        </div>

        <div className="stack-sm">
          <button
            type="button"
            className="btn btn-xs btn-ghost row-inline-xs"
            style={{ alignSelf: "flex-start" }}
            onClick={() => setShowBuiltins((prev) => !prev)}
          >
            {showBuiltins ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
            <span>Prompt mẫu có sẵn ({BUILTIN_PROMPT_TEMPLATES.length})</span>
          </button>

          {showBuiltins &&
            BUILTIN_PROMPT_TEMPLATES.map((t) => (
              <div key={t.id} className="card">
                <div className="row-between">
                  <div className="row-inline-sm">
                    <span className="font-semibold text-sm">{t.name}</span>
                    <span className="tag tag-neutral">Có sẵn</span>
                  </div>
                  <button
                    type="button"
                    className="btn btn-xs btn-ghost"
                    onClick={() => openDuplicate(t)}
                    title="Tạo bản sao vào Prompt của tôi để chỉnh sửa"
                  >
                    <Copy size={12} />
                    Nhân bản
                  </button>
                </div>
                <div className="rule-prompt-box">{t.prompt}</div>
              </div>
            ))}
        </div>
      </div>

      <Modal
        open={modalOpen}
        title={form.id ? "Sửa prompt mẫu" : "Thêm prompt mẫu mới"}
        onClose={() => setModalOpen(false)}
        footer={
          <>
            <button type="button" className="btn" onClick={() => setModalOpen(false)}>
              Hủy
            </button>
            <button type="button" className="btn btn-primary" onClick={handleSave}>
              Lưu prompt mẫu
            </button>
          </>
        }
      >
        <div className="field">
          <label>Tên prompt mẫu</label>
          <input
            className="input"
            value={form.name}
            onChange={(e) => setForm({ ...form, name: e.target.value })}
            placeholder="Ví dụ: Hỏi lộ trình AWS, Săn khách thiết kế web..."
            autoFocus
          />
        </div>
        <div className="field">
          <label>Nội dung tiêu chí để AI nhận diện</label>
          <textarea
            className="textarea"
            rows={5}
            value={form.prompt}
            onChange={(e) => setForm({ ...form, prompt: e.target.value })}
            placeholder="Mô tả rõ bài viết nào cần khớp và bài viết nào cần bỏ qua..."
          />
        </div>
      </Modal>

      <ConfirmDialog
        open={deleting !== null}
        title="Xóa prompt mẫu?"
        message={
          deleting
            ? `Bạn có chắc muốn xóa prompt mẫu "${deleting.name}"? Các quy tắc đã lưu trước đó sẽ không bị ảnh hưởng.`
            : ""
        }
        confirmLabel="Xóa mẫu"
        onConfirm={handleConfirmDelete}
        onCancel={() => setDeleting(null)}
      />
    </div>
  );
}

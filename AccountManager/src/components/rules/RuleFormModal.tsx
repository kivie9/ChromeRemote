import {
  MATCH_MODE_SELECT_OPTIONS,
  usesAiMode,
  usesKeywordMode,
} from "../../constants/statusMaps";
import type { PromptTemplatesController } from "../../hooks/usePromptTemplates";
import type { MatchMode, RuleUpsert } from "../../types";
import { CustomSelect } from "../ui/CustomSelect";
import { HelpTip } from "../ui/HelpTip";
import { Modal } from "../ui/Modal";
import { RulePromptPicker } from "./RulePromptPicker";

interface RuleFormModalProps {
  open: boolean;
  form: RuleUpsert;
  onChange: (next: RuleUpsert) => void;
  onClose: () => void;
  onSave: () => void;
  templates: PromptTemplatesController;
  onNotify?: (msg: string) => void;
}

export function RuleFormModal({
  open,
  form,
  onChange,
  onClose,
  onSave,
  templates,
  onNotify,
}: RuleFormModalProps) {
  const showAiFields = usesAiMode(form.match_mode);
  const showKwFields = usesKeywordMode(form.match_mode);

  return (
    <Modal
      open={open}
      title={form.id ? "Sửa quy tắc" : "Tạo quy tắc mới"}
      size="lg"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="btn" onClick={onClose}>
            Hủy
          </button>
          <button type="button" className="btn btn-primary" onClick={onSave}>
            Lưu quy tắc
          </button>
        </>
      }
    >
      <div className="modal-split">
        {/* Cột trái: Thông tin & Tiêu chí đánh giá */}
        <div className="modal-col">
          <div className="modal-col-heading">
            {showAiFields ? "Thông tin & Tiêu chí chấm AI" : "Thông tin quy tắc"}
          </div>

          <div className="form-grid">
            <div className="field">
              <label>Tên quy tắc</label>
              <input
                className="input"
                value={form.name}
                onChange={(e) => onChange({ ...form, name: e.target.value })}
                placeholder="Ví dụ: Tìm người hỏi ôn thi AWS"
              />
            </div>

            <div className="field">
              <label>
                Chế độ đánh giá
                <HelpTip text="Áp dụng cho cả lúc chạy chấm bài thật và Kiểm thử nhanh. 'Chỉ từ khóa' không gọi AI; 'Từ khóa + AI' lọc sơ bộ bằng từ khóa trước khi gửi sang AI." />
              </label>
              <CustomSelect
                value={form.match_mode}
                searchable={false}
                onChange={(v) => onChange({ ...form, match_mode: v as MatchMode })}
                options={MATCH_MODE_SELECT_OPTIONS.map((opt) => ({
                  value: opt.value,
                  label: opt.label,
                }))}
              />
            </div>
          </div>

          <div className="field">
            <label>Mô tả ngắn</label>
            <input
              className="input"
              value={form.description}
              onChange={(e) => onChange({ ...form, description: e.target.value })}
              placeholder="Ghi chú tùy chọn..."
            />
          </div>

          {showAiFields ? (
            <RulePromptPicker
              value={form.ai_prompt}
              onChange={(nextPrompt) => onChange({ ...form, ai_prompt: nextPrompt })}
              templates={templates}
              onNotify={onNotify}
            />
          ) : (
            <div className="card card-subtle text-xs text-secondary">
              Chế độ <b>Chỉ dùng Từ khóa / Regex</b> không cần Prompt AI và không tiêu tốn hạn mức
              API AI khi chấm bài viết.
            </div>
          )}
        </div>

        {/* Cột phải: Mẫu trả lời & Bộ lọc từ khóa (nếu có) */}
        <div className="modal-col">
          <div className="modal-col-heading">Câu trả lời</div>

          {showAiFields && (
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={form.ai_generate_reply}
                onChange={(e) => onChange({ ...form, ai_generate_reply: e.target.checked })}
              />
              <span>
                Cho AI tự soạn câu bình luận theo ngữ cảnh
                <HelpTip text="Bật: AI học văn phong từ mẫu bên dưới để viết tự nhiên. Tắt: chọn ngẫu nhiên 1 dòng mẫu cố định." />
              </span>
            </label>
          )}

          <div className="field">
            <label>
              {showAiFields && form.ai_generate_reply
                ? "Mẫu tham khảo cho AI (mỗi dòng 1 mẫu)"
                : "Mẫu trả lời cố định (mỗi dòng 1 mẫu, hỗ trợ {A|B})"}
            </label>
            <textarea
              className="textarea"
              rows={showKwFields ? 4 : 7}
              value={form.reply_templates.join("\n")}
              onChange={(e) => onChange({ ...form, reply_templates: e.target.value.split("\n") })}
              placeholder={"{Chào bạn|Bạn ơi}, mình thấy chỗ này ôn khá ổn nhé!"}
            />
          </div>

          {showKwFields && (
            <>
              <div className="modal-col-heading mt-1">Bộ lọc từ khóa &amp; Regex</div>
              <div className="form-grid">
                <div className="field">
                  <label>Từ khóa bắt buộc</label>
                  <input
                    className="input"
                    value={form.must_keywords}
                    onChange={(e) => onChange({ ...form, must_keywords: e.target.value })}
                    placeholder="ôn thi"
                  />
                </div>
                <div className="field">
                  <label>Từ khóa tùy chọn</label>
                  <input
                    className="input"
                    value={form.any_keywords}
                    onChange={(e) => onChange({ ...form, any_keywords: e.target.value })}
                    placeholder="ở đâu, xin review"
                  />
                </div>
                <div className="field">
                  <label>Từ khóa loại trừ</label>
                  <input
                    className="input"
                    value={form.exclude_keywords}
                    onChange={(e) => onChange({ ...form, exclude_keywords: e.target.value })}
                    placeholder="tuyển dụng, thanh lý"
                  />
                </div>
                <div className="field">
                  <label>Regex</label>
                  <input
                    className="input mono"
                    value={form.regex_pattern}
                    onChange={(e) => onChange({ ...form, regex_pattern: e.target.value })}
                  />
                </div>
              </div>
              <label className="checkbox-row">
                <input
                  type="checkbox"
                  checked={form.ignore_accents}
                  onChange={(e) => onChange({ ...form, ignore_accents: e.target.checked })}
                />
                Không phân biệt dấu tiếng Việt
              </label>
            </>
          )}
        </div>
      </div>
    </Modal>
  );
}

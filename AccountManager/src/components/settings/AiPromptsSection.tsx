import { useMemo, useState } from "react";
import { Eye, EyeOff, RotateCcw, Save } from "lucide-react";
import {
  DEFAULT_AI_PROMPTS,
  DEFAULT_RULE_PROMPT,
  DEFAULT_RULE_REPLY_TEMPLATES,
  SAMPLE_TEST_POST,
} from "../../constants/defaults";
import type { AiPromptConfig } from "../../types";

interface Props {
  prompts: AiPromptConfig;
  dirty: boolean;
  onChange: (patch: Partial<AiPromptConfig>) => void;
  onResetAll: () => void;
  onSave: () => void;
}

interface PromptFieldMeta {
  key: keyof AiPromptConfig;
  label: string;
  hint: string;
  rows: number;
  placeholders?: ReadonlyArray<string>;
}

interface ActionPromptGroup {
  id: string;
  badge: string;
  title: string;
  description: string;
  fields: ReadonlyArray<PromptFieldMeta>;
}

const ACTION_PROMPT_GROUPS: ReadonlyArray<ActionPromptGroup> = [
  {
    id: "evaluate",
    badge: "Chấm bài",
    title: "Chấm bài viết Facebook",
    description:
      "Chạy khi bấm Kiểm tra AI (hàng loạt / đơn lẻ) hoặc Kiểm thử nhanh trên Quy tắc ở chế độ AI / Kết hợp.",
    fields: [
      {
        key: "eval_system_prompt",
        label: "System Prompt (Vai trò & định dạng JSON trả về)",
        hint: 'Giữ nguyên 4 khóa JSON ("matched", "confidence", "reason", "suggested_reply") để hệ thống đọc được kết quả.',
        rows: 8,
      },
      {
        key: "eval_user_prompt_template",
        label: "User Prompt Template (Nội dung gửi kèm mỗi bài viết)",
        hint: "Các biến đặt trong dấu {{...}} sẽ được thay tự động bằng tiêu chí quy tắc, hướng dẫn soạn trả lời và nội dung bài viết.",
        rows: 6,
        placeholders: ["{{criteria}}", "{{reply_guide}}", "{{post_content}}"],
      },
    ],
  },
  {
    id: "reply",
    badge: "Soạn bình luận",
    title: "Hướng dẫn soạn bình luận tự động",
    description:
      "Đoạn chỉ dẫn được chèn vào vị trí {{reply_guide}} tùy theo Quy tắc có bật tùy chọn \"AI tự soạn câu trả lời\" hay không.",
    fields: [
      {
        key: "reply_guide_prompt",
        label: "Khi bật \"AI tự soạn câu trả lời\"",
        hint: "Biến {{examples}} chứa danh sách mẫu trả lời tham khảo từ Quy tắc (hoặc câu mặc định nếu chưa có mẫu).",
        rows: 3,
        placeholders: ["{{examples}}"],
      },
      {
        key: "no_reply_guide_prompt",
        label: "Khi tắt \"AI tự soạn câu trả lời\"",
        hint: "Yêu cầu AI chỉ chấm điểm khớp/không khớp và để trống câu bình luận gợi ý.",
        rows: 2,
      },
    ],
  },
  {
    id: "test",
    badge: "Test kết nối",
    title: "Kiểm tra kết nối nguồn AI",
    description:
      "Prompt nhẹ được gửi khi bấm nút \"Kiểm tra kết nối\" trên từng cấu hình AI để xác nhận API Key / Model / CLI hoạt động.",
    fields: [
      {
        key: "test_system_prompt",
        label: "System Prompt kiểm tra kết nối",
        hint: "Nên yêu cầu trả về một đối tượng JSON ngắn có khóa \"ok\".",
        rows: 2,
      },
      {
        key: "test_user_prompt",
        label: "User Prompt kiểm tra kết nối",
        hint: "Nội dung tin nhắn ping gửi tới model.",
        rows: 2,
      },
    ],
  },
];

function replaceAllTokens(source: string, token: string, value: string): string {
  return source.split(token).join(value);
}

function buildPreviewUserPrompt(prompts: AiPromptConfig, includeReply: boolean): string {
  const examples = `Tham khảo phong cách/thông tin từ các mẫu sau (viết lại cho tự nhiên theo đúng câu hỏi của bài viết):\n- ${DEFAULT_RULE_REPLY_TEMPLATES.join("\n- ")}`;
  const replyTemplate = prompts.reply_guide_prompt.trim() || DEFAULT_AI_PROMPTS.reply_guide_prompt;
  const replyGuide = includeReply
    ? replyTemplate.includes("{{examples}}")
      ? replaceAllTokens(replyTemplate, "{{examples}}", examples)
      : `${replyTemplate}\n${examples}`
    : prompts.no_reply_guide_prompt.trim() || DEFAULT_AI_PROMPTS.no_reply_guide_prompt;

  const userTemplate =
    prompts.eval_user_prompt_template.trim() || DEFAULT_AI_PROMPTS.eval_user_prompt_template;

  return replaceAllTokens(
    replaceAllTokens(
      replaceAllTokens(userTemplate, "{{criteria}}", DEFAULT_RULE_PROMPT),
      "{{reply_guide}}",
      replyGuide
    ),
    "{{post_content}}",
    SAMPLE_TEST_POST
  );
}

export function AiPromptsSection({ prompts, dirty, onChange, onResetAll, onSave }: Props) {
  const [showPreview, setShowPreview] = useState(false);
  const [previewWithReply, setPreviewWithReply] = useState(true);

  const customizedCount = useMemo(() => {
    const keys = Object.keys(DEFAULT_AI_PROMPTS) as Array<keyof AiPromptConfig>;
    return keys.filter((k) => prompts[k].trim() !== DEFAULT_AI_PROMPTS[k].trim()).length;
  }, [prompts]);

  const previewUserPrompt = useMemo(
    () => buildPreviewUserPrompt(prompts, previewWithReply),
    [prompts, previewWithReply]
  );

  const previewSystemPrompt =
    prompts.eval_system_prompt.trim() || DEFAULT_AI_PROMPTS.eval_system_prompt;

  return (
    <div className="stack-lg">
      <div className="panel">
        <div className="panel-header">
          <div className="row-inline">
            <div className="panel-title">Prompt theo từng hành động AI</div>
            <span className={`tag ${customizedCount > 0 ? "tag-accent" : "tag-neutral"}`}>
              {customizedCount > 0 ? `Đã tùy chỉnh ${customizedCount} mục` : "Đang dùng mặc định"}
            </span>
          </div>
          <div className="row-inline">
            <button
              className="btn btn-sm"
              type="button"
              onClick={() => setShowPreview((v) => !v)}
            >
              {showPreview ? <EyeOff size={13} /> : <Eye size={13} />}
              {showPreview ? "Ẩn xem trước" : "Xem trước Prompt"}
            </button>
            <button
              className="btn btn-sm"
              type="button"
              disabled={customizedCount === 0}
              onClick={onResetAll}
              title="Đưa toàn bộ prompt về nội dung mặc định ban đầu"
            >
              <RotateCcw size={13} />
              Reset mặc định
            </button>
            <button className="btn btn-primary btn-sm" type="button" onClick={onSave}>
              <Save size={13} />
              {dirty ? "Lưu cấu hình *" : "Lưu cấu hình"}
            </button>
          </div>
        </div>

        {showPreview && (
          <div className="panel-body prompt-preview-banner">
            <div className="row-between">
              <div className="text-xs font-medium">
                Xem trước nội dung thực tế gửi sang AI (với quy tắc & bài viết mẫu)
              </div>
              <label className="checkbox-row text-xs">
                <input
                  type="checkbox"
                  checked={previewWithReply}
                  onChange={(e) => setPreviewWithReply(e.target.checked)}
                />
                Bật AI tự soạn câu trả lời
              </label>
            </div>

            <div className="prompt-preview-grid">
              <div className="prompt-preview-box">
                <div className="prompt-preview-label">SYSTEM PROMPT</div>
                <pre className="prompt-preview-code">{previewSystemPrompt}</pre>
              </div>
              <div className="prompt-preview-box">
                <div className="prompt-preview-label">USER PROMPT</div>
                <pre className="prompt-preview-code">{previewUserPrompt}</pre>
              </div>
            </div>
          </div>
        )}
      </div>

      {ACTION_PROMPT_GROUPS.map((group) => (
        <div key={group.id} className="panel">
          <div className="panel-header">
            <div className="stack-xs">
              <div className="row-inline">
                <span className="tag tag-accent">{group.badge}</span>
                <div className="panel-title">{group.title}</div>
              </div>
              <div className="text-xs text-muted">{group.description}</div>
            </div>
          </div>

          <div className="panel-body stack-md">
            {group.fields.map((field) => {
              const value = prompts[field.key];
              const isModified = value.trim() !== DEFAULT_AI_PROMPTS[field.key].trim();
              return (
                <div key={field.key} className="field">
                  <div className="row-between">
                    <div className="row-inline">
                      <label>{field.label}</label>
                      <span className={`tag ${isModified ? "tag-accent" : "tag-neutral"}`}>
                        {isModified ? "Đã sửa" : "Mặc định"}
                      </span>
                    </div>
                    <button
                      type="button"
                      className="btn btn-ghost btn-xs"
                      disabled={!isModified}
                      onClick={() => onChange({ [field.key]: DEFAULT_AI_PROMPTS[field.key] })}
                      title="Khôi phục prompt này về mặc định"
                    >
                      <RotateCcw size={11} />
                      Reset mặc định
                    </button>
                  </div>

                  <textarea
                    className="textarea mono prompt-textarea"
                    rows={field.rows}
                    value={value}
                    onChange={(e) => onChange({ [field.key]: e.target.value })}
                  />

                  <div className="field-hint prompt-field-footer">
                    <span>{field.hint}</span>
                    {field.placeholders && field.placeholders.length > 0 && (
                      <span className="prompt-placeholder-list">
                        {field.placeholders.map((ph) => (
                          <code key={ph} className="prompt-placeholder-chip">
                            {ph}
                          </code>
                        ))}
                      </span>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      ))}
    </div>
  );
}

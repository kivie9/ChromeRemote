import { Pencil, Trash2 } from "lucide-react";
import {
  MATCH_MODE_LABELS,
  usesKeywordMode,
} from "../../constants/statusMaps";
import type { Rule } from "../../types";

interface RuleCardProps {
  rule: Rule;
  onEdit: () => void;
  onRequestDelete: () => void;
}

export function RuleCard({ rule, onEdit, onRequestDelete }: RuleCardProps) {
  const modeBadge = MATCH_MODE_LABELS[rule.match_mode] ?? MATCH_MODE_LABELS.ai;

  return (
    <div className="card">
      <div className="row-between">
        <div>
          <div className="row-inline">
            <span className="font-semibold">{rule.name}</span>
            <span className={`tag ${modeBadge.cls}`}>{modeBadge.label}</span>
          </div>
          {rule.description && <div className="text-xs text-muted mt-1">{rule.description}</div>}
        </div>
        <div className="row-inline-xs">
          <button type="button" className="btn btn-sm btn-ghost" onClick={onEdit} title="Sửa quy tắc">
            <Pencil size={13} />
          </button>
          <button
            type="button"
            className="btn btn-sm btn-ghost"
            onClick={onRequestDelete}
            title="Xóa quy tắc"
          >
            <Trash2 size={13} />
          </button>
        </div>
      </div>

      {rule.ai_prompt && (
        <div className="rule-prompt-box">
          <b>Tiêu chí AI:</b> {rule.ai_prompt}
        </div>
      )}

      {usesKeywordMode(rule.match_mode) && (
        <div className="row-inline-sm flex-wrap text-xs">
          {rule.must_keywords && <span className="tag tag-accent">Bắt buộc: {rule.must_keywords}</span>}
          {rule.any_keywords && <span className="tag tag-neutral">Chứa 1 trong: {rule.any_keywords}</span>}
          {rule.exclude_keywords && (
            <span className="tag tag-danger">Loại trừ: {rule.exclude_keywords}</span>
          )}
        </div>
      )}

      <div className="text-xs text-secondary">
        {rule.ai_generate_reply
          ? "AI tự soạn câu trả lời theo ngữ cảnh (tham khảo mẫu)"
          : `${rule.reply_templates.length} mẫu câu trả lời cố định`}
      </div>
    </div>
  );
}

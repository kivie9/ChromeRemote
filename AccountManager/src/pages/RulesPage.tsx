import { useState } from "react";
import { Plus } from "lucide-react";
import { PromptTemplatesPanel } from "../components/rules/PromptTemplatesPanel";
import { RuleCard } from "../components/rules/RuleCard";
import { RuleFormModal } from "../components/rules/RuleFormModal";
import { RuleQuickTestPanel } from "../components/rules/RuleQuickTestPanel";
import { ConfirmDialog } from "../components/ui/ConfirmDialog";
import { createEmptyRuleForm } from "../constants/defaults";
import { MATCH_MODE, usesAiMode, usesKeywordMode } from "../constants/statusMaps";
import { usePromptTemplates } from "../hooks/usePromptTemplates";
import { api } from "../lib/api";
import type { Rule, RuleUpsert } from "../types";
import { formatError } from "../utils/error";

interface Props {
  rules: Rule[];
  onRefresh: () => void;
  onNotify: (msg: string) => void;
}

export function RulesPage({ rules, onRefresh, onNotify }: Props) {
  const promptTemplates = usePromptTemplates();
  const [rightTab, setRightTab] = useState<"templates" | "test">("templates");
  const [modalOpen, setModalOpen] = useState(false);
  const [form, setForm] = useState<RuleUpsert>(() => createEmptyRuleForm());
  const [deletingRule, setDeletingRule] = useState<Rule | null>(null);

  const openCreate = () => {
    setForm(createEmptyRuleForm());
    setModalOpen(true);
  };

  const openEdit = (r: Rule) => {
    setForm({
      id: r.id,
      name: r.name,
      description: r.description,
      match_mode: r.match_mode,
      ai_prompt: r.ai_prompt,
      ai_generate_reply: r.ai_generate_reply,
      must_keywords: r.must_keywords,
      any_keywords: r.any_keywords,
      exclude_keywords: r.exclude_keywords,
      regex_pattern: r.regex_pattern,
      ignore_accents: r.ignore_accents,
      reply_templates: r.reply_templates.length > 0 ? r.reply_templates : [""],
    });
    setModalOpen(true);
  };

  const saveRule = async () => {
    if (!form.name.trim()) {
      onNotify("Vui lòng nhập tên quy tắc");
      return;
    }
    if (usesAiMode(form.match_mode) && !form.ai_prompt.trim()) {
      onNotify("Vui lòng nhập mô tả tiêu chí để AI đánh giá");
      return;
    }
    if (
      usesKeywordMode(form.match_mode) &&
      !form.must_keywords.trim() &&
      !form.any_keywords.trim() &&
      !form.regex_pattern.trim()
    ) {
      onNotify("Vui lòng nhập ít nhất 1 từ khóa bắt buộc, từ khóa tùy chọn hoặc biểu thức Regex");
      return;
    }
    const cleaned: RuleUpsert = {
      ...form,
      ai_generate_reply:
        form.match_mode === MATCH_MODE.KEYWORD ? false : form.ai_generate_reply,
      reply_templates: form.reply_templates.map((s) => s.trim()).filter(Boolean),
    };
    try {
      await api.upsertRule(cleaned);
      setModalOpen(false);
      onNotify(form.id ? "Đã cập nhật quy tắc" : "Đã tạo quy tắc mới");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi lưu quy tắc: ${formatError(err)}`);
    }
  };

  const confirmDelete = async () => {
    if (!deletingRule) return;
    const id = deletingRule.id;
    setDeletingRule(null);
    try {
      await api.deleteRule(id);
      onNotify("Đã xóa quy tắc");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi xóa: ${formatError(err)}`);
    }
  };

  return (
    <div className="split-2">
      <div className="panel">
        <div className="panel-header">
          <div className="panel-title">Bộ quy tắc nhận diện & Mẫu trả lời</div>
          <button type="button" className="btn btn-primary" onClick={openCreate}>
            <Plus size={14} />
            Thêm quy tắc
          </button>
        </div>

        <div className="panel-body stack-md">
          {rules.length === 0 ? (
            <div className="empty-state">Chưa có quy tắc nào.</div>
          ) : (
            rules.map((r) => (
              <RuleCard
                key={r.id}
                rule={r}
                onEdit={() => openEdit(r)}
                onRequestDelete={() => setDeletingRule(r)}
              />
            ))
          )}
        </div>
      </div>

      <div className="stack-sm">
        <div className="filter-tabs">
          <button
            type="button"
            className={`filter-tab ${rightTab === "templates" ? "active" : ""}`}
            onClick={() => setRightTab("templates")}
          >
            Thư viện Prompt mẫu
            <span className="filter-tab-count tabular">
              {promptTemplates.customTemplates.length}
            </span>
          </button>
          <button
            type="button"
            className={`filter-tab ${rightTab === "test" ? "active" : ""}`}
            onClick={() => setRightTab("test")}
          >
            Kiểm thử nhanh
          </button>
        </div>

        {rightTab === "templates" ? (
          <PromptTemplatesPanel templates={promptTemplates} onNotify={onNotify} />
        ) : (
          <RuleQuickTestPanel rules={rules} onNotify={onNotify} />
        )}
      </div>

      <RuleFormModal
        open={modalOpen}
        form={form}
        onChange={setForm}
        onClose={() => setModalOpen(false)}
        onSave={saveRule}
        templates={promptTemplates}
        onNotify={onNotify}
      />

      <ConfirmDialog
        open={deletingRule !== null}
        title="Xóa quy tắc?"
        message={
          deletingRule
            ? `Bạn có chắc muốn xóa quy tắc "${deletingRule.name}"? Các nhiệm vụ đang gắn quy tắc này cũng sẽ bị xóa.`
            : ""
        }
        confirmLabel="Xóa quy tắc"
        onConfirm={confirmDelete}
        onCancel={() => setDeletingRule(null)}
      />
    </div>
  );
}

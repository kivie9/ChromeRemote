import { useEffect, useState } from "react";
import { FlaskConical } from "lucide-react";
import { SAMPLE_TEST_POST } from "../../constants/defaults";
import { api } from "../../lib/api";
import type { MatchOutcome, Rule } from "../../types";
import { formatError } from "../../utils/error";
import { CustomSelect } from "../ui/CustomSelect";

interface RuleQuickTestPanelProps {
  rules: Rule[];
  onNotify: (msg: string) => void;
}

export function RuleQuickTestPanel({ rules, onNotify }: RuleQuickTestPanelProps) {
  const [selectedRuleId, setSelectedRuleId] = useState<number>(rules[0]?.id ?? 0);
  const [samplePost, setSamplePost] = useState(SAMPLE_TEST_POST);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<MatchOutcome | null>(null);

  useEffect(() => {
    if (rules.length === 0) {
      setSelectedRuleId(0);
    } else if (!rules.some((r) => r.id === selectedRuleId)) {
      setSelectedRuleId(rules[0].id);
    }
  }, [rules, selectedRuleId]);

  const runQuickTest = async () => {
    const rule = rules.find((r) => r.id === selectedRuleId) ?? rules[0];
    if (!rule) return;
    setTesting(true);
    setTestResult(null);
    try {
      const res = await api.testRuleMatch(samplePost, rule.id);
      setTestResult(res);
    } catch (err) {
      onNotify(`Lỗi kiểm thử: ${formatError(err)}`);
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="panel-title">Kiểm thử nhanh quy tắc</div>
      </div>
      <div className="panel-body stack-md">
        <div className="field">
          <label>Chọn quy tắc kiểm thử</label>
          <CustomSelect
            value={String(selectedRuleId)}
            onChange={(v) => setSelectedRuleId(Number(v))}
            placeholder="Chọn quy tắc..."
            searchPlaceholder="Tìm quy tắc..."
            options={rules.map((r) => ({
              value: String(r.id),
              label: r.name,
            }))}
          />
        </div>

        <div className="field">
          <label>Dán thử nội dung 1 bài viết Facebook</label>
          <textarea
            className="textarea"
            rows={4}
            value={samplePost}
            onChange={(e) => setSamplePost(e.target.value)}
          />
        </div>

        <button
          type="button"
          className="btn btn-primary"
          onClick={runQuickTest}
          disabled={rules.length === 0 || testing}
        >
          <FlaskConical size={14} />
          {testing ? "AI đang phân tích..." : "Chạy kiểm thử"}
        </button>

        {testResult && (
          <div className="card card-subtle">
            <div className="row-inline flex-wrap">
              <span className={`tag ${testResult.matched ? "tag-success" : "tag-neutral"}`}>
                {testResult.matched ? "KHỚP MẪU" : "KHÔNG KHỚP"}
              </span>
              <span className="text-sm text-secondary">{testResult.reason}</span>
            </div>

            {testResult.sample_reply && (
              <div>
                <div className="text-xs text-muted mb-1">Câu trả lời đề xuất:</div>
                <div className="reply-preview-box">{testResult.sample_reply}</div>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

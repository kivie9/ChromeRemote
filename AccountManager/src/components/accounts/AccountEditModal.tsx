import { useEffect, useState } from "react";
import type { Account } from "../../types";
import { Modal } from "../ui/Modal";

interface AccountEditModalProps {
  account: Account | null;
  onClose: () => void;
  onSave: (id: number, fbName: string, note: string, enabled: boolean) => Promise<void>;
  onResetFbUid: (id: number) => Promise<void>;
}

export function AccountEditModal({
  account,
  onClose,
  onSave,
  onResetFbUid,
}: AccountEditModalProps) {
  const [fbName, setFbName] = useState("");
  const [note, setNote] = useState("");
  const [enabled, setEnabled] = useState(true);
  const [saving, setSaving] = useState(false);
  const [resettingUid, setResettingUid] = useState(false);

  useEffect(() => {
    if (!account) return;
    setFbName(account.fb_name);
    setNote(account.note);
    setEnabled(account.enabled);
  }, [account]);

  const handleSave = async () => {
    if (!account) return;
    setSaving(true);
    try {
      await onSave(account.id, fbName.trim(), note.trim(), enabled);
    } finally {
      setSaving(false);
    }
  };

  const handleResetUid = async () => {
    if (!account || resettingUid) return;
    setResettingUid(true);
    try {
      await onResetFbUid(account.id);
    } finally {
      setResettingUid(false);
    }
  };

  return (
    <Modal
      open={account !== null}
      title={account ? `Cập nhật tài khoản: ${account.shortcut_name}` : ""}
      onClose={onClose}
      footer={
        <>
          <button type="button" className="btn" onClick={onClose}>
            Hủy
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={handleSave}
            disabled={saving}
          >
            {saving ? "Đang lưu..." : "Lưu thay đổi"}
          </button>
        </>
      }
    >
      <div className="field">
        <label>Tên hiển thị Facebook</label>
        <input
          className="input"
          value={fbName}
          onChange={(e) => setFbName(e.target.value)}
          placeholder="Ví dụ: Nguyễn Văn Long"
        />
      </div>
      <div className="field">
        <label>Ghi chú</label>
        <textarea
          className="textarea"
          value={note}
          onChange={(e) => setNote(e.target.value)}
          placeholder="Ghi chú vai trò tài khoản, nhóm đang tham gia..."
        />
      </div>
      <label className="checkbox-row">
        <input
          type="checkbox"
          checked={enabled}
          onChange={(e) => setEnabled(e.target.checked)}
        />
        Cho phép tài khoản này tham gia chạy nhiệm vụ
      </label>
      {account?.fb_uid && (
        <div className="card card-subtle stack-sm">
          <div className="row-between">
            <div className="text-xs">
              <div className="text-muted">Facebook UID đang liên kết</div>
              <div className="mono font-medium">{account.fb_uid}</div>
            </div>
            <button
              type="button"
              className="btn btn-sm"
              onClick={handleResetUid}
              disabled={resettingUid || saving}
            >
              {resettingUid ? "Đang gỡ..." : "Gỡ liên kết UID"}
            </button>
          </div>
          <div className="text-xs text-muted">
            Nếu bạn vừa đổi sang tài khoản Facebook khác trên Chrome profile này, hãy gỡ liên kết
            để lần chạy tiếp theo tự gắn UID mới.
          </div>
        </div>
      )}
    </Modal>
  );
}

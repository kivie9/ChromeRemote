import { useState } from "react";
import { ExternalLink, Pencil, RefreshCw } from "lucide-react";
import { AccountEditModal } from "../components/accounts/AccountEditModal";
import { StatCard } from "../components/ui/StatCard";
import { api } from "../lib/api";
import type { Account } from "../types";
import { formatError } from "../utils/error";

interface Props {
  accounts: Account[];
  onRefresh: () => void;
  onNotify: (msg: string) => void;
}

export function AccountsPage({ accounts, onRefresh, onNotify }: Props) {
  const [syncing, setSyncing] = useState(false);
  const [editing, setEditing] = useState<Account | null>(null);

  const handleSync = async () => {
    setSyncing(true);
    try {
      const count = await api.syncProfilesFromCsv();
      onNotify(`Đã đồng bộ ${count} tài khoản từ profiles.csv`);
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi đồng bộ: ${formatError(err)}`);
    } finally {
      setSyncing(false);
    }
  };

  const handleOpenChrome = async (acc: Account) => {
    try {
      await api.openAccountChrome(acc.id);
      onNotify(`Đang mở Chrome cho tài khoản ${acc.shortcut_name}`);
    } catch (err) {
      onNotify(`Không thể mở Chrome: ${formatError(err)}`);
    }
  };

  const handleSaveMeta = async (id: number, fbName: string, note: string, enabled: boolean) => {
    try {
      await api.updateAccountMeta(id, fbName, note, enabled);
      setEditing(null);
      onNotify("Đã lưu thông tin tài khoản");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi lưu: ${formatError(err)}`);
    }
  };

  const handleResetFbUid = async (id: number) => {
    try {
      await api.resetAccountFbUid(id);
      setEditing((prev) => (prev && prev.id === id ? { ...prev, fb_uid: "" } : prev));
      onNotify("Đã gỡ liên kết Facebook UID. Lần chạy tới sẽ tự nhận UID mới.");
      onRefresh();
    } catch (err) {
      onNotify(`Lỗi gỡ UID: ${formatError(err)}`);
    }
  };

  const activeCount = accounts.filter((a) => a.enabled).length;
  const totalRepliesToday = accounts.reduce((sum, a) => sum + a.replies_today, 0);

  return (
    <div>
      <div className="stats-row">
        <StatCard label="Tổng tài khoản" value={accounts.length} />
        <StatCard label="Đang hoạt động" value={activeCount} />
        <StatCard label="Bình luận hôm nay" value={totalRepliesToday} />
        <StatCard label="Nguồn dữ liệu" value="profiles.csv" compact />
      </div>

      <div className="panel">
        <div className="panel-header">
          <div className="panel-title">Danh sách Chrome Profile</div>
          <button type="button" className="btn btn-primary" onClick={handleSync} disabled={syncing}>
            <RefreshCw size={14} />
            {syncing ? "Đang đồng bộ..." : "Đồng bộ từ profiles.csv"}
          </button>
        </div>

        {accounts.length === 0 ? (
          <div className="empty-state">
            Chưa có tài khoản nào. Hãy bấm <b>Đồng bộ từ profiles.csv</b> hoặc kiểm tra thư mục{" "}
            <span className="mono">ChromeProfile</span> trong mục Cài đặt.
          </div>
        ) : (
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Tên Profile</th>
                  <th>Thư mục</th>
                  <th>Tên Facebook / Ghi chú</th>
                  <th>Trạng thái</th>
                  <th>Bình luận hôm nay</th>
                  <th>Chạy gần nhất</th>
                  <th className="text-right">Thao tác</th>
                </tr>
              </thead>
              <tbody>
                {accounts.map((acc) => (
                  <tr key={acc.id}>
                    <td>
                      <div className="row-inline font-medium">
                        <span className="color-dot" style={{ background: acc.theme_color }} />
                        {acc.shortcut_name}
                      </div>
                    </td>
                    <td className="mono text-secondary">{acc.profile_dir}</td>
                    <td>
                      <div className={acc.fb_name ? "font-medium" : ""}>
                        {acc.fb_name || <span className="text-muted">Chưa đặt tên</span>}
                      </div>
                      {acc.fb_uid && <div className="text-xs text-muted mono">UID: {acc.fb_uid}</div>}
                      {acc.note && <div className="text-xs text-muted">{acc.note}</div>}
                    </td>
                    <td>
                      <span className={`tag ${acc.enabled ? "tag-success" : "tag-neutral"}`}>
                        {acc.enabled ? "Sẵn sàng" : "Tạm tắt"}
                      </span>
                    </td>
                    <td className="tabular">{acc.replies_today}</td>
                    <td className="tabular text-muted text-sm">{acc.last_run_at || "—"}</td>
                    <td>
                      <div className="row-actions-end">
                        <button
                          type="button"
                          className="btn btn-sm"
                          onClick={() => handleOpenChrome(acc)}
                          title="Mở Chrome với profile này để đăng nhập Facebook"
                        >
                          <ExternalLink size={13} />
                          Mở Chrome
                        </button>
                        <button
                          type="button"
                          className="btn btn-sm btn-ghost"
                          onClick={() => setEditing(acc)}
                          title="Chỉnh sửa ghi chú"
                        >
                          <Pencil size={13} />
                        </button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <AccountEditModal
        account={editing}
        onClose={() => setEditing(null)}
        onSave={handleSaveMeta}
        onResetFbUid={handleResetFbUid}
      />
    </div>
  );
}

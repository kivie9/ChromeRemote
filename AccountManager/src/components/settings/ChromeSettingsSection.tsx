import { useState } from "react";
import { FolderOpen, Save } from "lucide-react";
import { DEFAULT_DEBUG_PORT } from "../../constants/defaults";
import { THEME_MODE } from "../../constants/statusMaps";
import { api } from "../../lib/api";
import { CustomSelect } from "../ui/CustomSelect";
import { HelpTip } from "../ui/HelpTip";
import type { AppSettings, ResolvedChrome, ThemeMode } from "../../types";
import { formatError } from "../../utils/error";

interface ChromeSettingsSectionProps {
  form: AppSettings;
  detectedChrome: ResolvedChrome | null;
  onChange: (patch: Partial<AppSettings>) => void;
  onSave: () => void;
  onNotify?: (msg: string) => void;
}

export function ChromeSettingsSection({
  form,
  detectedChrome,
  onChange,
  onSave,
  onNotify,
}: ChromeSettingsSectionProps) {
  const [pickingDir, setPickingDir] = useState(false);

  const handlePickProfileDir = async () => {
    if (pickingDir) return;
    setPickingDir(true);
    try {
      const selected = await api.pickDirectory(
        form.chrome_profile_dir,
        "Chọn thư mục ChromeProfile (chứa profiles.csv & ProfileData)"
      );
      if (selected) {
        onChange({ chrome_profile_dir: selected });
      }
    } catch (err) {
      onNotify?.(`Không thể mở hộp thoại chọn thư mục: ${formatError(err)}`);
    } finally {
      setPickingDir(false);
    }
  };

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="panel-title">Trình duyệt Chrome & Giao diện</div>
        <button className="btn btn-primary" onClick={onSave} type="button">
          <Save size={14} />
          Lưu toàn bộ cài đặt
        </button>
      </div>

      <div className="panel-body stack-md">
        <div className="field">
          <label>Thư mục ChromeProfile (chứa profiles.csv & ProfileData)</label>
          <div className="row-inline">
            <input
              className="input mono flex-1"
              value={form.chrome_profile_dir}
              onChange={(e) => onChange({ chrome_profile_dir: e.target.value })}
              placeholder="Chọn thư mục chứa profiles.csv & ProfileData"
            />
            <button
              className="btn shrink-0"
              type="button"
              disabled={pickingDir}
              onClick={handlePickProfileDir}
            >
              <FolderOpen size={14} />
              {pickingDir ? "Đang chọn..." : "Chọn thư mục"}
            </button>
          </div>
        </div>

        <div className="field">
          <label>Đường dẫn chrome.exe thủ công (để trống để tự động dò)</label>
          <input
            className="input mono"
            value={form.chrome_exe_override}
            onChange={(e) => onChange({ chrome_exe_override: e.target.value })}
            placeholder="Để trống để tự dò chrome\chrome.exe hoặc Chrome cài sẵn"
          />
          <div className="field-hint">
            {detectedChrome ? (
              <>
                Đang nhận diện: <span className="mono">{detectedChrome.path}</span> (
                {detectedChrome.source})
              </>
            ) : (
              <span className="text-danger">
                Chưa tìm thấy chrome.exe — hãy nhập đường dẫn thủ công ở trên.
              </span>
            )}
          </div>
        </div>

        <div className="form-grid">
          <div className="field">
            <label>
              Cổng Remote Debugging (CDP)
              <HelpTip
                text={`Giữ mặc định ${DEFAULT_DEBUG_PORT} trừ khi bị trùng cổng với phần mềm khác. Nếu Chrome đang mở sẵn từ shortcut ở cổng khác (vd 9222), ứng dụng sẽ tự nhận diện qua DevToolsActivePort.`}
              />
            </label>
            <input
              className="input tabular"
              type="number"
              value={form.debug_port}
              onChange={(e) =>
                onChange({ debug_port: Number(e.target.value) || DEFAULT_DEBUG_PORT })
              }
            />
          </div>

          <div className="field">
            <label>Chủ đề giao diện</label>
            <CustomSelect
              value={form.theme}
              searchable={false}
              onChange={(v) => onChange({ theme: v as ThemeMode })}
              options={[
                { value: THEME_MODE.SYSTEM, label: "Theo hệ thống Windows" },
                { value: THEME_MODE.LIGHT, label: "Giao diện Sáng" },
                { value: THEME_MODE.DARK, label: "Giao diện Tối" },
              ]}
            />
          </div>
        </div>

        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={form.close_chrome_after_run}
            onChange={(e) => onChange({ close_chrome_after_run: e.target.checked })}
          />
          Tự động đóng cửa sổ Chrome sau khi hoàn tất mỗi phiên nhiệm vụ
        </label>

        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={form.minimize_to_tray}
            onChange={(e) => onChange({ minimize_to_tray: e.target.checked })}
          />
          Thu gọn xuống khay hệ thống (System Tray) khi đóng cửa sổ để giữ lịch chạy tự động
        </label>
      </div>
    </div>
  );
}

import { useEffect, useState } from "react";
import { ChromeSettingsSection } from "../components/settings/ChromeSettingsSection";
import { TelegramSettingsSection } from "../components/settings/TelegramSettingsSection";
import { api } from "../lib/api";
import type { AppSettings, ResolvedChrome } from "../types";
import { formatError } from "../utils/error";

interface Props {
  settings: AppSettings;
  onSaved: (s: AppSettings) => void;
  onNotify: (msg: string) => void;
}

export function SettingsPage({ settings, onSaved, onNotify }: Props) {
  const [form, setForm] = useState<AppSettings>(settings);
  const [dirty, setDirty] = useState(false);
  const [detectedChrome, setDetectedChrome] = useState<ResolvedChrome | null>(null);

  useEffect(() => {
    if (!dirty) {
      setForm(settings);
    }
  }, [settings, dirty]);

  useEffect(() => {
    api.detectChrome().then(setDetectedChrome).catch(() => setDetectedChrome(null));
  }, []);

  const patchForm = (patch: Partial<AppSettings>) => {
    setDirty(true);
    setForm((prev) => ({ ...prev, ...patch }));
  };

  const handleSave = async () => {
    try {
      await api.saveSettings(form);
      setDirty(false);
      onSaved(form);
      const found = await api.detectChrome();
      setDetectedChrome(found);
      onNotify("Đã lưu cài đặt");
    } catch (err) {
      onNotify(`Lỗi lưu cài đặt: ${formatError(err)}`);
    }
  };

  return (
    <div className="settings-container stack-lg">
      <ChromeSettingsSection
        form={form}
        detectedChrome={detectedChrome}
        onChange={patchForm}
        onSave={handleSave}
        onNotify={onNotify}
      />

      <TelegramSettingsSection
        form={form}
        onChange={patchForm}
        onSave={handleSave}
        onNotify={onNotify}
      />
    </div>
  );
}

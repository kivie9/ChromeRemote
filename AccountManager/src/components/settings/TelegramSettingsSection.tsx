import { useState } from "react";
import { Eye, EyeOff, Save, Search, Send } from "lucide-react";
import { DEFAULT_TELEGRAM_CONFIG } from "../../constants/defaults";
import { TELEGRAM_TARGET_TYPE, TELEGRAM_TARGET_TYPE_OPTIONS } from "../../constants/statusMaps";
import { api } from "../../lib/api";
import type { AppSettings, TelegramConfig, TelegramTargetType } from "../../types";
import { formatError } from "../../utils/error";
import { CustomSelect } from "../ui/CustomSelect";
import { HelpTip } from "../ui/HelpTip";

interface TelegramSettingsSectionProps {
  form: AppSettings;
  onChange: (patch: Partial<AppSettings>) => void;
  onSave: () => void;
  onNotify?: (msg: string) => void;
}

function getChatIdMeta(targetType: TelegramTargetType) {
  switch (targetType) {
    case TELEGRAM_TARGET_TYPE.TOPIC:
      return {
        label: "Chat ID của Nhóm (Forum)",
        placeholder: "VD: -1001234567890",
        help: "ID của Nhóm đã bật Topics (bắt đầu bằng -100...). Thêm bot vào nhóm, nhắn /start trong Topic cần gửi rồi bấm 'Tự lấy cấu hình'.",
      };
    case TELEGRAM_TARGET_TYPE.CHANNEL_COMMENT:
      return {
        label: "Chat ID của Nhóm thảo luận (Discussion Group)",
        placeholder: "VD: -1001234567890",
        help: "Bình luận của bài Channel thực chất nằm trong Nhóm thảo luận gắn với Channel. Hãy thêm bot vào Nhóm thảo luận, vào mục Comments của bài đăng đó nhắn /start rồi bấm 'Tự lấy cấu hình'.",
      };
    default:
      return {
        label: "Chat ID nhận báo cáo",
        placeholder: "VD: 123456789, -100... hoặc @ten_channel",
        help: "ID chat cá nhân, nhóm thường hoặc kênh Telegram (nếu là Kênh công khai có thể dùng @ten_channel, hoặc thêm bot làm Admin kênh rồi dùng ID -100...).",
      };
  }
}

export function TelegramSettingsSection({
  form,
  onChange,
  onSave,
  onNotify,
}: TelegramSettingsSectionProps) {
  const [showToken, setShowToken] = useState(false);
  const [testing, setTesting] = useState(false);
  const [detecting, setDetecting] = useState(false);
  const [statusBanner, setStatusBanner] = useState<{ ok: boolean; text: string } | null>(null);

  const telegram: TelegramConfig = {
    ...DEFAULT_TELEGRAM_CONFIG,
    ...(form.telegram ?? {}),
  };

  const targetMeta =
    TELEGRAM_TARGET_TYPE_OPTIONS.find((o) => o.value === telegram.target_type) ??
    TELEGRAM_TARGET_TYPE_OPTIONS[0];
  const chatIdMeta = getChatIdMeta(telegram.target_type);

  const isTopicMode = telegram.target_type === TELEGRAM_TARGET_TYPE.TOPIC;
  const isChannelCommentMode = telegram.target_type === TELEGRAM_TARGET_TYPE.CHANNEL_COMMENT;
  const missingRequiredTarget =
    !telegram.bot_token.trim() ||
    !telegram.chat_id.trim() ||
    (isTopicMode && !telegram.topic_id.trim()) ||
    (isChannelCommentMode && !telegram.reply_to_message_id.trim());

  const updateTelegram = (patch: Partial<TelegramConfig>) => {
    setStatusBanner(null);
    onChange({
      telegram: {
        ...telegram,
        ...patch,
      },
    });
  };

  const handleTest = async () => {
    if (testing) return;
    setTesting(true);
    setStatusBanner(null);
    try {
      const msg = await api.testTelegramConnection(telegram);
      setStatusBanner({ ok: true, text: msg });
      onNotify?.(msg);
    } catch (err) {
      const msg = formatError(err);
      setStatusBanner({ ok: false, text: msg });
      onNotify?.(`Lỗi gửi Telegram: ${msg}`);
    } finally {
      setTesting(false);
    }
  };

  const handleDetectChatId = async () => {
    if (detecting) return;
    setDetecting(true);
    setStatusBanner(null);
    try {
      const detected = await api.detectTelegramChatId(telegram.bot_token);
      onChange({
        telegram: {
          ...telegram,
          target_type: detected.target_type,
          chat_id: detected.chat_id,
          topic_id: detected.topic_id,
          reply_to_message_id: detected.reply_to_message_id,
        },
      });
      const extraParts: string[] = [];
      if (detected.topic_id) extraParts.push(`Topic ID: ${detected.topic_id}`);
      if (detected.reply_to_message_id) {
        extraParts.push(`ID bài đăng: ${detected.reply_to_message_id}`);
      }
      const extraSuffix = extraParts.length > 0 ? ` · ${extraParts.join(" · ")}` : "";
      const modeName =
        TELEGRAM_TARGET_TYPE_OPTIONS.find((o) => o.value === detected.target_type)?.label ??
        detected.target_type;
      const okMsg = `Đã nhận diện [${modeName}] — Chat ID: ${detected.chat_id}${extraSuffix} (${detected.label}). Hãy bấm Lưu cài đặt.`;
      setStatusBanner({ ok: true, text: okMsg });
      onNotify?.(`Đã tự điền cấu hình Telegram (${detected.label})`);
    } catch (err) {
      const msg = formatError(err);
      setStatusBanner({ ok: false, text: msg });
    } finally {
      setDetecting(false);
    }
  };

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="row-inline">
          <div className="panel-title">Thông báo Telegram</div>
          <span className={`tag ${telegram.enabled ? "tag-success" : "tag-neutral"}`}>
            {telegram.enabled ? "Đang bật" : "Đang tắt"}
          </span>
        </div>

        <div className="row-inline-xs">
          <button
            className="btn btn-sm"
            type="button"
            disabled={testing || missingRequiredTarget}
            onClick={handleTest}
            title="Gửi thử 1 tin nhắn theo cấu hình hiện tại"
          >
            <Send size={13} />
            {testing ? "Đang gửi..." : "Test gửi tin"}
          </button>
          <button className="btn btn-primary btn-sm" onClick={onSave} type="button">
            <Save size={13} />
            Lưu cài đặt
          </button>
        </div>
      </div>

      <div className="panel-body stack-md">
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={telegram.enabled}
            onChange={(e) => updateTelegram({ enabled: e.target.checked })}
          />
          Bật gửi báo cáo nhiệm vụ qua Telegram
        </label>

        <div className="form-grid">
          <div className="field">
            <label>
              Bot Token
              <HelpTip text="Tạo bot qua @BotFather trên Telegram (/newbot) để lấy Token. Token được mã hóa bảo mật (Windows DPAPI) khi lưu trên máy." />
            </label>
            <div className="input-with-action">
              <input
                className="input mono"
                type={showToken ? "text" : "password"}
                value={telegram.bot_token}
                onChange={(e) => updateTelegram({ bot_token: e.target.value })}
                placeholder="123456789:AAH..."
              />
              <button
                type="button"
                className="btn btn-ghost btn-sm input-action-btn"
                onClick={() => setShowToken((v) => !v)}
                title={showToken ? "Ẩn Bot Token" : "Hiện Bot Token"}
              >
                {showToken ? <EyeOff size={14} /> : <Eye size={14} />}
              </button>
            </div>
          </div>

          <div className="field">
            <label>Kiểu nơi nhận</label>
            <CustomSelect
              value={telegram.target_type}
              searchable={false}
              onChange={(v) => updateTelegram({ target_type: v as TelegramTargetType })}
              options={TELEGRAM_TARGET_TYPE_OPTIONS.map((o) => ({
                value: o.value,
                label: o.label,
              }))}
            />
            <div className="field-hint">{targetMeta.description}</div>
          </div>
        </div>

        <div className={isTopicMode || isChannelCommentMode ? "form-grid" : "field"}>
          <div className="field">
            <label>
              {chatIdMeta.label}
              <HelpTip text={chatIdMeta.help} />
            </label>
            <div className="row-inline">
              <input
                className="input mono flex-1"
                value={telegram.chat_id}
                onChange={(e) => updateTelegram({ chat_id: e.target.value })}
                placeholder={chatIdMeta.placeholder}
              />
              <button
                className="btn shrink-0"
                type="button"
                disabled={detecting || !telegram.bot_token.trim()}
                onClick={handleDetectChatId}
                title="Đọc tin nhắn gần nhất gửi tới bot để tự nhận diện Kiểu nơi nhận, Chat ID và Topic / Bài đăng"
              >
                <Search size={14} />
                {detecting ? "Đang dò..." : "Tự lấy cấu hình"}
              </button>
            </div>
          </div>

          {isTopicMode && (
            <div className="field">
              <label>
                Topic ID (<span className="mono">message_thread_id</span>)
                <HelpTip text="ID của Topic trong nhóm Forum. Cách lấy: chuột phải 1 tin nhắn trong Topic → Copy Message Link. Với link https://t.me/c/5807555189/42/99 thì Topic ID là 42 (số thứ 2); với link .../6?thread=42 thì Topic ID là 42 (số sau ?thread=). Lưu ý: số /1 là Topic General mặc định." />
              </label>
              <input
                className="input mono"
                value={telegram.topic_id}
                onChange={(e) => updateTelegram({ topic_id: e.target.value })}
                placeholder="VD: 42 (1 là Topic General)"
              />
            </div>
          )}

          {isChannelCommentMode && (
            <div className="field">
              <label>
                ID bài đăng trong Nhóm thảo luận (<span className="mono">reply_to_message_id</span>)
                <HelpTip text="ID của bài viết Channel được tự động chuyển tiếp sang Nhóm thảo luận. Cách dễ nhất: thêm bot vào Nhóm thảo luận, mở mục Comments của bài Channel đó, nhắn /start rồi bấm 'Tự lấy cấu hình'." />
              </label>
              <input
                className="input mono"
                value={telegram.reply_to_message_id}
                onChange={(e) => updateTelegram({ reply_to_message_id: e.target.value })}
                placeholder="VD: 1337"
              />
            </div>
          )}
        </div>

        <div className="stack-sm">
          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={telegram.notify_on_task_complete}
              onChange={(e) => updateTelegram({ notify_on_task_complete: e.target.checked })}
            />
            Gửi báo cáo tổng hợp bài viết khi nhiệm vụ chạy xong (số bài quét, bài trùng, bài khớp, đã trả lời...)
          </label>

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={telegram.notify_on_task_error}
              onChange={(e) => updateTelegram({ notify_on_task_error: e.target.checked })}
            />
            Gửi cảnh báo khi nhiệm vụ gặp lỗi dừng đột ngột
          </label>
        </div>

        {statusBanner && (
          <div className={`alert-banner ${statusBanner.ok ? "alert-success" : "alert-danger"}`}>
            {statusBanner.text}
          </div>
        )}

        <div className="field-hint stack-sm">
          {isTopicMode ? (
            <>
              <div>
                <b>Hướng dẫn lấy Chat ID &amp; Topic ID (Nhóm bật Topics):</b>
              </div>
              <div>
                1. Thêm bot vào Nhóm đã bật <b>Topics</b> (nên cấp quyền Admin / quyền gửi tin).
              </div>
              <div>
                2. <b>Cách tự động:</b> mở đúng Topic cần gửi → nhắn{" "}
                <span className="mono">/start</span> → bấm <b>Tự lấy cấu hình</b>.
              </div>
              <div>
                3. <b>Cách lấy thủ công (Copy Message Link):</b> chuột phải 1 tin nhắn trong Topic →{" "}
                <b>Copy Message Link</b>:
              </div>
              <div className="text-xs text-secondary">
                • Dạng <span className="mono">https://t.me/c/5807555189/42/99</span> (hoặc{" "}
                <span className="mono">.../42</span>) → Chat ID:{" "}
                <span className="mono">-1005807555189</span> (thêm <span className="mono">-100</span>{" "}
                vào số đầu), Topic ID: <span className="mono">42</span> (số thứ 2).
                <br />• Dạng <span className="mono">https://t.me/c/5807555189/6?thread=42</span> → Chat
                ID: <span className="mono">-1005807555189</span>, Topic ID:{" "}
                <span className="mono">42</span> (số sau <span className="mono">?thread=</span>).
                <br />• Lưu ý: số <span className="mono">/1</span> là Topic <b>General</b> mặc định
                (app tự gửi vào General nếu điền <span className="mono">1</span> hoặc chọn kiểu
                Chat/Nhóm thường).
              </div>
            </>
          ) : isChannelCommentMode ? (
            <>
              <div>
                <b>Hướng dẫn lấy ID Nhóm thảo luận &amp; ID bài đăng (Comments bài Channel):</b>
              </div>
              <div>
                1. Đảm bảo Channel đã gắn <b>Discussion Group</b> (<i>Manage Channel → Discussion</i>)
                và <b>thêm bot vào chính Nhóm thảo luận đó</b> (thêm vào Channel không tự thêm vào Nhóm
                thảo luận).
              </div>
              <div>
                2. <b>Cách tự động:</b> mở mục <b>Comments</b> dưới bài đăng Channel cần nhận báo cáo →
                nhắn <span className="mono">/start</span> → bấm <b>Tự lấy cấu hình</b>.
              </div>
              <div>
                3. <b>Cách lấy thủ công:</b> bấm vào mục <b>Comments</b> (hoặc mở{" "}
                <b>View Discussion</b>), chuột phải vào bài gốc hoặc 1 bình luận bên trong →{" "}
                <b>Copy Message Link</b>:
              </div>
              <div className="text-xs text-secondary">
                • Dạng <span className="mono">https://t.me/c/6002075731/4</span> → Chat ID:{" "}
                <span className="mono">-1006002075731</span>, ID bài đăng:{" "}
                <span className="mono">4</span>.
                <br />• Dạng <span className="mono">https://t.me/c/6002075731/6?thread=4</span> → Chat
                ID: <span className="mono">-1006002075731</span>, ID bài đăng:{" "}
                <span className="mono">4</span> (số sau <span className="mono">?thread=</span>).
                <br />• Không copy link ở ngoài Channel vì Chat ID của Channel khác với Nhóm thảo luận.
              </div>
            </>
          ) : (
            <>
              <div>
                <b>Hướng dẫn nhanh (Chat cá nhân / Nhóm thường / Kênh):</b>
              </div>
              <div>
                1. Tạo bot tại <span className="mono">@BotFather</span> (
                <span className="mono">/newbot</span>) và dán Bot Token vào ô trên.
              </div>
              <div>
                2. <b>Cách tự động:</b> nhắn <span className="mono">/start</span> cho bot (hoặc thêm bot
                làm Admin Channel/Nhóm rồi đăng 1 tin) → bấm <b>Tự lấy cấu hình</b>.
              </div>
              <div>
                3. <b>Cách lấy thủ công:</b> chuột phải 1 tin nhắn → <b>Copy Message Link</b> (vd{" "}
                <span className="mono">https://t.me/c/5807555189/1</span>) → thêm{" "}
                <span className="mono">-100</span> vào cụm số đầu thành{" "}
                <span className="mono">-1005807555189</span> (kênh công khai có thể dùng{" "}
                <span className="mono">@ten_channel</span>).
              </div>
            </>
          )}
          <div className="text-xs text-muted">
            Lưu ý: Link mời dạng <span className="mono">https://t.me/+...</span> không chứa Chat ID;
            hãy luôn dùng <b>Copy Message Link</b> của 1 tin nhắn bên trong.
          </div>
        </div>
      </div>
    </div>
  );
}

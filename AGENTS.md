# Quy tắc Kiến trúc & Bảo trì — ChromeMCP / AccountManager

Tài liệu này quy định các nguyên tắc bắt buộc khi thêm mới hoặc chỉnh sửa code trong `AccountManager` nhằm tránh hardcode rải rác và trùng lặp logic.

## 1. Không hardcode giá trị rải rác (Single Source of Truth)

### Backend (`AccountManager/src-tauri/src`)
- Mọi hằng số domain, tên sự kiện Tauri, khóa `settings`, URL, tên file/thư mục, giới hạn và thời gian chờ (`timeout`, `sleep`, `limit`) **phải** khai báo tại `src-tauri/src/constants.rs`.
- **Cấm** viết chuỗi trạng thái thô (`"new"`, `"pending_approval"`, `"replied"`, `"failed"`, `"ignored"`, `"ai"`, `"hybrid"`, `"keyword"`, `"include"`, `"exclude"`, `"task-log"`, `"runner-status"`, `"data-updated"`, ...) trực tiếp trong `commands/`, `db/`, `facebook/`, `scheduler.rs`, `services/`.
- Mọi tiện ích dùng chung (`now_timestamp`, `today_like_prefix`, `normalize_whitespace_lower`, `truncate_chars`, `lock_unpoisoned`) phải dùng từ `src-tauri/src/utils.rs`.

### Frontend (`AccountManager/src`)
- **Giá trị mặc định, giới hạn form, URL, Tauri events, `localStorage` keys:** đặt tại `src/constants/defaults.ts`.
- **Trạng thái, mode, danh sách option dropdown/tab & predicate (`usesAiMode`, `usesKeywordMode`, `canReplyPost`):** đặt tại `src/constants/statusMaps.ts`.
- **Điều hướng (`NAV_ITEMS`, `NAV_TITLES`):** đặt tại `src/constants/navigation.ts`.
- **Metadata nhà cung cấp AI (host, preset, nhóm select):** đặt tại `src/constants/aiPresets.ts`.
- **Cấm** viết chuỗi trạng thái thô hoặc magic numbers trực tiếp trong `pages/` và `components/`.

## 2. Tách tầng & chống lặp logic (Rule of 2)

### Backend
- `commands/*.rs`: chỉ là lớp IPC mỏng (nhận tham số, gọi `services/` hoặc `db/`, map lỗi sang `String`). Không viết luồng nghiệp vụ nhiều bước trong command handler.
- `services/*.rs`: chứa logic điều phối nghiệp vụ (đánh giá bài viết, duyệt gửi bình luận, v.v.).
- Khởi chạy Chrome phải luôn đi qua `resolve_chrome_launch_context()` và `build_chrome_command()` trong `profiles.rs`.
- `db/settings.rs`: dùng `Database::get_default_settings()` thay vì tự gọi `default_chrome_profile_dir()` rải rác; đọc settings bằng 1 câu query.
- `db/*.rs`: dùng hằng `*_SELECT_SQL` và `sql_placeholders()` khi câu query xuất hiện từ 2 lần trở lên.
- `ai/http.rs` & `ai/cli.rs`: dùng chung `send_json_request()` và bảng `STANDARD_CLI_SPECS` khi thêm provider mới.
- `facebook/dom_scripts.rs`: mọi helper JS dùng chung giữa các script phải đặt trong macro `common_dom_helpers_js!`.

### Frontend
- **Hooks dùng chung:**
  - Dùng `usePersistedState` (`src/hooks/usePersistedState.ts`) cho mọi state lưu `localStorage`.
  - Dùng `useTauriEvent` (`src/hooks/useTauriEvent.ts`) cho mọi Tauri event listener (tránh rò rỉ ở React StrictMode).
  - Tách logic filter/state phức tạp của page sang hook riêng (như `usePostsFilter`).
- **Utilities dùng chung:** dùng `normalizeVi` (`src/utils/text.ts`), `omitKey` (`src/utils/object.ts`), `buildFilterOptions` (`src/utils/postGrouping.ts`), `formatError` (`src/utils/error.ts`).
- **Component UI:**
  - Không copy-paste JSX giữa các chế độ hiển thị (ví dụ Grid vs List) → tách subcomponent dùng chung.
  - Không gọi side-effect (`onNotify`, `setState` khác) bên trong updater function của `setState(prev => ...)`.

## 3. Kiểm tra trước khi hoàn tất thay đổi

Chạy lệnh sau trong thư mục `AccountManager/`:
```bash
npm run check
```
Lệnh này kiểm tra đồng thời `tsc --noEmit`, `cargo clippy -D warnings`, và `cargo test`. Mọi thay đổi phải pass sạch (0 lỗi, 0 warning).

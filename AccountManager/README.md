# AccountManager (Quản Lý Tài Khoản)

Ứng dụng desktop xây dựng bằng **Tauri v2 + React + Vite + Rust**.

---

## 1. Chạy chế độ phát triển (Hot Reload)

Mở **PowerShell** hoặc **CMD** tại thư mục `AccountManager/` và chạy:

```powershell
cd AccountManager
npm run tauri dev
```

- **Frontend (`.tsx`, `.ts`, `.css`):** Vite tự động **Hot Reload (HMR)** ngay lập tức khi lưu file, không cần tắt app.
- **Backend Rust (`src-tauri/src/*.rs`):** Tauri tự phát hiện thay đổi, compile lại và mở lại cửa sổ app.
- Bấm **`Ctrl + Shift + I`** (hoặc chuột phải → **Inspect**) ngay trong cửa sổ app để mở DevTools.

### Các chế độ chạy bổ sung
| Lệnh | Mục đích |
| :--- | :--- |
| `npm run tauri dev` | Chạy đầy đủ Frontend + Backend với Hot Reload |
| `npm run tauri dev -- --no-watch` | Chỉ Hot Reload Frontend, không tự compile lại Rust khi sửa file |
| `npm run dev` | Chỉ bật giao diện tại `http://localhost:1420` trên trình duyệt *(các lệnh gọi Rust `invoke` sẽ không chạy được)* |
| `npm run check` | Kiểm tra đồng thời `tsc --noEmit`, `cargo clippy -D warnings`, và `cargo test` |
| `npm run tauri build` | Build bản cài đặt / `.exe` release |

---

## 2. Lưu ý & Lỗi thường gặp (Troubleshooting)

### 1. Chạy `npm run tauri dev` trên Git Bash (`MINGW64`) bị tự dừng ngay
- **Nguyên nhân:** Tauri CLI trên Windows hay bị thoát sớm khi chạy trong PTY của Git Bash (`MINGW64`).
- **Cách khắc phục:**
  - Dùng **PowerShell** hoặc **CMD** (khuyên dùng).
  - Nếu vẫn muốn chạy trong Git Bash, dùng `winpty`:
    ```bash
    winpty npm.cmd run tauri dev
    ```

### 2. Mở file `target\debug\account-manager.exe` báo `localhost refused to connect`
- **Nguyên nhân:** Bản debug tải giao diện từ Vite dev server (`http://localhost:1420`), không nhúng sẵn `dist/`. Nếu click đúp trực tiếp khi chưa chạy `npm run dev`, WebView2 sẽ không kết nối được.
- **Cách khắc phục:**
  - Không click đúp file trong `target\debug\`; hãy chạy bằng `npm run tauri dev`.
  - Hoặc chạy `npm run dev` trước rồi bấm **Refresh** trên cửa sổ debug.

### 3. Đóng cửa sổ app thì `npm run tauri dev` cũng dừng theo
- Đây là hành vi mặc định của Tauri: muốn giữ Hot Reload hoạt động, **cứ để nguyên cửa sổ app mở** (thu nhỏ hoặc chia đôi màn hình) trong lúc chỉnh sửa code.

### 4. Chạy song song `dev` và `build` có xung đột không?
- **Thư mục `dist/`:** **Không xung đột** (khác với `.next/` của Next.js). Vite dev chạy hoàn toàn trong RAM, không đọc/ghi vào `dist/`.
- **Thư mục `src-tauri/target/`:** Cargo tự tách `target/debug/` và `target/release/`. Nếu chạy `tauri build` đúng lúc `tauri dev` đang compile Rust, lệnh sau chỉ tự đứng chờ Cargo nhả lock rồi chạy tiếp, không hỏng file.
- **Mở song song app `.exe` đã build và bản `tauri dev`:** Cả 2 cùng dùng chung `AccountManager/data/app.db`, Scheduler và cổng Chrome `9225`. Tránh để cả 2 cửa sổ chạy tác vụ cào bài/trả lời cùng một lúc để không bị khóa DB hoặc đụng cổng Chrome.

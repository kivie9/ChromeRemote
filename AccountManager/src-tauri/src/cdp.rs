use anyhow::{anyhow, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::Path;
use std::process::Child;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};

use crate::constants::{paths, timings, urls};
use crate::profiles::build_chrome_command;

type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Đọc cổng debug đang hoạt động từ file `DevToolsActivePort` trong `user_data_dir` (nếu Chrome đã mở sẵn qua shortcut).
pub fn read_devtools_active_port(user_data_dir: &Path) -> Option<u16> {
    let content = std::fs::read_to_string(user_data_dir.join(paths::DEVTOOLS_ACTIVE_PORT_FILE)).ok()?;
    let first_line = content.lines().map(str::trim).find(|l| !l.is_empty())?;
    let port = first_line.parse::<u16>().ok()?;
    (port > 0).then_some(port)
}

fn cdp_http_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(timings::CDP_HTTP_TIMEOUT_SECS))
            .build()
            .expect("valid reqwest client for CDP")
    })
}

fn cdp_endpoint(debug_port: u16, path: &str) -> String {
    format!("http://127.0.0.1:{}{}", debug_port, path)
}

#[derive(Debug, Deserialize)]
struct CdpTarget {
    id: String,
    #[serde(rename = "type")]
    target_type: String,
    #[serde(default)]
    url: String,
    #[serde(rename = "webSocketDebuggerUrl")]
    ws_url: Option<String>,
}

pub struct ChromeSession {
    child: Option<Child>,
    ws: WsStream,
    next_id: u64,
    debug_port: u16,
    target_id: String,
    close_tab_on_finish: bool,
    close_browser_on_finish: bool,
    launched_by_us: bool,
}

impl ChromeSession {
    /// Mở trực tiếp `initial_url` (không mở tab `about:blank`).
    /// Nếu Chrome đã chạy sẵn trên `debug_port`, mở 1 tab mới thẳng tới `initial_url`.
    pub async fn launch(
        chrome_exe: &str,
        user_data_dir: &Path,
        profile_dir: &str,
        debug_port: u16,
        initial_url: &str,
        close_tab_on_finish: bool,
        close_browser_on_finish: bool,
    ) -> Result<Self> {
        let client = cdp_http_client();

        let mut candidate_ports = vec![debug_port];
        if let Some(active) = read_devtools_active_port(user_data_dir) {
            if active != debug_port {
                candidate_ports.push(active);
            }
        }

        let mut child: Option<Child> = None;
        let mut launched_by_us = false;
        let mut chosen_target: Option<CdpTarget> = None;
        let mut chrome_already_running = false;
        let mut active_port = debug_port;

        // 1. Kiểm tra xem Chrome đã chạy sẵn trên debug_port hoặc cổng DevToolsActivePort chưa
        for &port in &candidate_ports {
            let probe_list_url = cdp_endpoint(port, "/json/list");
            if let Ok(resp) = client.get(&probe_list_url).send().await {
                if resp.status().is_success() {
                    if let Ok(existing_targets) = resp.json::<Vec<CdpTarget>>().await {
                        chrome_already_running = true;
                        active_port = port;
                        let existing_ids: HashSet<String> =
                            existing_targets.into_iter().map(|t| t.id).collect();
                        // Mở cửa sổ mới đúng profile_dir thay vì /json/new (tránh mở nhầm profile đang focus)
                        let mut cmd = build_chrome_command(
                            chrome_exe,
                            user_data_dir,
                            profile_dir,
                            active_port,
                            &["--new-window"],
                            Some(initial_url),
                        );
                        cmd.spawn().with_context(|| {
                            format!(
                                "Không thể mở cửa sổ Chrome mới cho profile '{}' tại {}",
                                profile_dir, chrome_exe
                            )
                        })?;
                        chosen_target = poll_for_page_target(
                            client,
                            &probe_list_url,
                            timings::CDP_NEW_WINDOW_POLL_ATTEMPTS,
                            &existing_ids,
                        )
                        .await;
                        break;
                    }
                }
            }
        }

        // 2. Nếu chưa có Chrome chạy sẵn → khởi chạy Chrome mở thẳng initial_url
        if !chrome_already_running && chosen_target.is_none() {
            let list_url = cdp_endpoint(active_port, "/json/list");
            let window_arg = format!("--window-size={}", timings::CDP_WINDOW_SIZE);
            let mut cmd = build_chrome_command(
                chrome_exe,
                user_data_dir,
                profile_dir,
                active_port,
                &[&window_arg],
                Some(initial_url),
            );

            let spawned = cmd
                .spawn()
                .with_context(|| format!("Không thể khởi chạy Chrome tại {}", chrome_exe))?;
            child = Some(spawned);
            launched_by_us = true;

            let empty_ids = HashSet::new();
            chosen_target = poll_for_page_target(
                client,
                &list_url,
                timings::CDP_STARTUP_POLL_ATTEMPTS,
                &empty_ids,
            )
            .await;
        }

        let target = chosen_target.ok_or_else(|| {
            anyhow!(
                "Không kết nối được cổng debug {} của Chrome. Có thể một cửa sổ Chrome khác dùng chung ProfileData đang mở nhưng không bật Remote Debugging — hãy đóng các cửa sổ Chrome đó rồi thử lại.",
                active_port
            )
        })?;

        let ws_url = target
            .ws_url
            .ok_or_else(|| anyhow!("Tab Chrome không có webSocketDebuggerUrl"))?;

        let (ws, _) = connect_async(&ws_url)
            .await
            .with_context(|| format!("Không mở được WebSocket CDP tới {}", ws_url))?;

        let mut session = Self {
            child,
            ws,
            next_id: 1,
            debug_port: active_port,
            target_id: target.id,
            close_tab_on_finish,
            close_browser_on_finish,
            launched_by_us,
        };

        let _ = session.send_command("Page.enable", json!({})).await;
        let _ = session.send_command("Runtime.enable", json!({})).await;
        session.wait_for_load().await;

        // Đảm bảo tab thực sự đang ở đúng initial_url (tránh trường hợp Chrome gắn nhầm vào tab cũ/newtab)
        let current_url = session
            .eval_json("window.location.href || ''")
            .await
            .ok()
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_default();
        if current_url.is_empty()
            || current_url.starts_with("about:")
            || current_url.starts_with("chrome://")
            || (!current_url.contains(urls::FACEBOOK_DOMAIN)
                && initial_url.contains(urls::FACEBOOK_DOMAIN))
        {
            session.navigate(initial_url).await?;
        }

        Ok(session)
    }

    pub async fn send_command(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;

        let payload = json!({
            "id": id,
            "method": method,
            "params": params,
        });

        self.ws
            .send(Message::Text(payload.to_string()))
            .await
            .with_context(|| format!("Lỗi gửi lệnh CDP {}", method))?;

        let timeout = Duration::from_secs(timings::CDP_CMD_TIMEOUT_SECS);
        let res = tokio::time::timeout(timeout, async {
            while let Some(msg) = self.ws.next().await {
                let msg = msg.with_context(|| format!("Lỗi đọc phản hồi CDP {}", method))?;
                if let Message::Text(txt) = msg {
                    if let Ok(val) = serde_json::from_str::<Value>(&txt) {
                        if val.get("id").and_then(|v| v.as_u64()) == Some(id) {
                            if let Some(err) = val.get("error") {
                                return Err(anyhow!("Lỗi CDP {}: {}", method, err));
                            }
                            return Ok(val.get("result").cloned().unwrap_or(Value::Null));
                        }
                    }
                }
            }
            Err(anyhow!("Kết nối WebSocket CDP đã bị đóng bất ngờ"))
        })
        .await
        .map_err(|_| anyhow!("Quá thời gian chờ phản hồi lệnh CDP {}", method))??;

        Ok(res)
    }

    pub async fn wait_for_load(&mut self) {
        for _ in 0..timings::CDP_LOAD_POLL_ATTEMPTS {
            tokio::time::sleep(Duration::from_millis(timings::CDP_POLL_INTERVAL_MS)).await;
            if let Ok(state) = self.eval_json("document.readyState").await {
                if state.as_str() == Some("complete") {
                    break;
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(timings::CDP_POST_LOAD_SETTLE_SECS)).await;
    }

    pub async fn navigate(&mut self, url: &str) -> Result<()> {
        self.send_command("Page.navigate", json!({ "url": url }))
            .await?;
        self.wait_for_load().await;
        Ok(())
    }

    pub async fn eval_json(&mut self, expression: &str) -> Result<Value> {
        let res = self
            .send_command(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "returnByValue": true,
                    "awaitPromise": true
                }),
            )
            .await?;

        if let Some(exc) = res.get("exceptionDetails") {
            return Err(anyhow!("Lỗi thực thi JS trên trang: {}", exc));
        }
        Ok(res
            .get("result")
            .and_then(|r| r.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    pub async fn insert_text(&mut self, text: &str) -> Result<()> {
        self.send_command("Input.insertText", json!({ "text": text }))
            .await?;
        Ok(())
    }

    pub async fn hover_point(&mut self, x: f64, y: f64) -> Result<()> {
        let pre_x = (x - timings::CDP_HOVER_PRE_OFFSET_PX).max(timings::CDP_HOVER_MIN_X_PX);
        self.send_command(
            "Input.dispatchMouseEvent",
            json!({
                "type": "mouseMoved",
                "x": pre_x,
                "y": y
            }),
        )
        .await?;
        tokio::time::sleep(Duration::from_millis(timings::CDP_HOVER_SETTLE_MS)).await;
        self.send_command(
            "Input.dispatchMouseEvent",
            json!({
                "type": "mouseMoved",
                "x": x,
                "y": y
            }),
        )
        .await?;
        Ok(())
    }

    pub async fn press_enter(&mut self) -> Result<()> {
        self.send_command(
            "Input.dispatchKeyEvent",
            json!({
                "type": "rawKeyDown",
                "windowsVirtualKeyCode": timings::CDP_KEY_ENTER,
                "nativeVirtualKeyCode": timings::CDP_KEY_ENTER,
                "key": "Enter",
                "code": "Enter"
            }),
        )
        .await?;
        self.send_command(
            "Input.dispatchKeyEvent",
            json!({
                "type": "keyUp",
                "windowsVirtualKeyCode": timings::CDP_KEY_ENTER,
                "nativeVirtualKeyCode": timings::CDP_KEY_ENTER,
                "key": "Enter",
                "code": "Enter"
            }),
        )
        .await?;
        Ok(())
    }

    pub async fn get_facebook_c_user(&mut self) -> Result<Option<String>> {
        if let Ok(res) = self
            .send_command(
                "Network.getCookies",
                json!({ "urls": [urls::FACEBOOK_HOME] }),
            )
            .await
        {
            if let Some(cookies) = res.get("cookies").and_then(|v| v.as_array()) {
                if let Some(uid) = find_c_user_cookie(cookies, false) {
                    return Ok(Some(uid));
                }
            }
        }

        if let Ok(res) = self.send_command("Storage.getCookies", json!({})).await {
            if let Some(cookies) = res.get("cookies").and_then(|v| v.as_array()) {
                if let Some(uid) = find_c_user_cookie(cookies, true) {
                    return Ok(Some(uid));
                }
            }
        }

        Ok(None)
    }

    pub async fn finish(mut self) {
        if self.close_tab_on_finish {
            let close_url = cdp_endpoint(self.debug_port, &format!("/json/close/{}", self.target_id));
            let _ = cdp_http_client().get(&close_url).send().await;
            tokio::time::sleep(Duration::from_millis(timings::CDP_CLOSE_DELAY_MS)).await;
        }

        if self.close_tab_on_finish && self.close_browser_on_finish && self.launched_by_us {
            let _ = self.send_command("Browser.close", json!({})).await;
            tokio::time::sleep(Duration::from_millis(timings::CDP_CLOSE_DELAY_MS)).await;
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        } else {
            // Giữ trình duyệt mở nếu người dùng cấu hình không đóng Chrome
            let _ = self.child.take();
        }
    }
}

impl Drop for ChromeSession {
    fn drop(&mut self) {
        if self.close_tab_on_finish && self.close_browser_on_finish && self.launched_by_us {
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

async fn poll_for_page_target(
    client: &reqwest::Client,
    list_url: &str,
    attempts: usize,
    exclude_ids: &HashSet<String>,
) -> Option<CdpTarget> {
    for attempt in 0..attempts {
        if let Ok(resp) = client.get(list_url).send().await {
            if let Ok(targets) = resp.json::<Vec<CdpTarget>>().await {
                let pages: Vec<CdpTarget> = targets
                    .into_iter()
                    .filter(|t| {
                        t.target_type == "page"
                            && t.ws_url.is_some()
                            && !exclude_ids.contains(&t.id)
                    })
                    .collect();

                // Ưu tiên chọn đúng tab đã bắt đầu tải URL thật (không phải about:blank / chrome://)
                if let Some(exact) = pages.iter().position(|t| {
                    !t.url.is_empty()
                        && !t.url.starts_with("about:")
                        && !t.url.starts_with("chrome://")
                }) {
                    return pages.into_iter().nth(exact);
                }
                if attempt >= timings::CDP_STARTUP_FALLBACK_ATTEMPT {
                    if let Some(first) = pages.into_iter().next() {
                        return Some(first);
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(timings::CDP_POLL_INTERVAL_MS)).await;
    }
    None
}

fn find_c_user_cookie(cookies: &[Value], check_domain: bool) -> Option<String> {
    for c in cookies {
        if check_domain {
            let domain = c.get("domain").and_then(|v| v.as_str()).unwrap_or("");
            if !domain.contains(urls::FACEBOOK_DOMAIN) {
                continue;
            }
        }
        let name = c.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name == "c_user" {
            let value = c.get("value").and_then(|v| v.as_str()).unwrap_or("").trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_devtools_active_port() {
        let dir = std::env::temp_dir().join(format!("cmcp_cdp_port_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        assert_eq!(read_devtools_active_port(&dir), None);

        let port_file = dir.join(paths::DEVTOOLS_ACTIVE_PORT_FILE);
        std::fs::write(&port_file, "9222\n/devtools/browser/xyz\n").unwrap();
        assert_eq!(read_devtools_active_port(&dir), Some(9222));

        std::fs::write(&port_file, "invalid\n9222\n").unwrap();
        assert_eq!(read_devtools_active_port(&dir), None);

        let _ = std::fs::remove_dir_all(&dir);
    }
}

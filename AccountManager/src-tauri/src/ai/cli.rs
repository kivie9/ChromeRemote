use anyhow::{anyhow, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

use crate::constants::{ai_providers, defaults};
use crate::utils::truncate_chars;

use super::{AiProfile, DetectedCli};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const CLI_ERR_MAX_CHARS: usize = 400;
const STDIN_JSON_INSTRUCTION: &str =
    "Đọc nội dung và yêu cầu từ stdin, trả về duy nhất 1 JSON object hợp lệ.";

struct CliProviderSpec {
    provider_id: &'static str,
    default_cmd: &'static str,
    base_args: &'static [&'static str],
    model_flag: &'static str,
}

const STANDARD_CLI_SPECS: &[CliProviderSpec] = &[
    CliProviderSpec {
        provider_id: ai_providers::CLI_GEMINI,
        default_cmd: "gemini",
        base_args: &["-p", STDIN_JSON_INSTRUCTION, "-o", "text"],
        model_flag: "-m",
    },
    CliProviderSpec {
        provider_id: ai_providers::CLI_CLAUDE,
        default_cmd: "claude",
        base_args: &["-p", "--output-format", "text"],
        model_flag: "--model",
    },
    CliProviderSpec {
        provider_id: ai_providers::CLI_OPENCODE,
        default_cmd: "opencode",
        base_args: &["run"],
        model_flag: "--model",
    },
    CliProviderSpec {
        provider_id: ai_providers::CLI_COPILOT,
        default_cmd: "copilot",
        base_args: &["-s", "-p", STDIN_JSON_INSTRUCTION],
        model_flag: "--model",
    },
    CliProviderSpec {
        provider_id: ai_providers::CLI_QWEN,
        default_cmd: "qwen",
        base_args: &["-p", STDIN_JSON_INSTRUCTION, "-o", "text"],
        model_flag: "-m",
    },
];

fn resolve_cli_cmd<'a>(config: &'a AiProfile, default_cmd: &'a str) -> &'a str {
    let trimmed = config.cli_command.trim();
    if trimmed.is_empty() {
        default_cmd
    } else {
        trimmed
    }
}

/// Tách chuỗi đối số CLI hỗ trợ dấu ngoặc kép/đơn đơn giản.
pub fn split_cli_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else if c == '\\' && q == '"' {
                    if let Some(&next_c) = chars.peek() {
                        if next_c == '"' || next_c == '\\' {
                            current.push(chars.next().unwrap());
                        } else {
                            current.push(c);
                        }
                    } else {
                        current.push(c);
                    }
                } else {
                    current.push(c);
                }
            }
            None => {
                if c == '"' || c == '\'' {
                    quote = Some(c);
                } else if c.is_whitespace() {
                    if !current.is_empty() {
                        args.push(std::mem::take(&mut current));
                    }
                } else {
                    current.push(c);
                }
            }
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

/// Thay thế placeholder `{model}` và `{prompt}` trong danh sách đối số CLI.
/// Trả về `(args, used_prompt_placeholder)`.
pub fn substitute_cli_args(
    extra_args: Vec<String>,
    model: &str,
    full_prompt: &str,
) -> (Vec<String>, bool) {
    let mut used_prompt_placeholder = false;
    let mut args = Vec::with_capacity(extra_args.len());
    for a in extra_args {
        let replaced = a.replace("{model}", model);
        if replaced.contains("{prompt}") {
            used_prompt_placeholder = true;
            args.push(replaced.replace("{prompt}", full_prompt));
        } else {
            args.push(replaced);
        }
    }
    (args, used_prompt_placeholder)
}

/// Lấy danh sách thư mục tìm kiếm CLI trên Windows (kết hợp PATH hiện tại, PATH hệ thống mới nhất và các thư mục cài đặt phổ biến).
fn collect_search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut push_unique = |p: PathBuf| {
        if p.as_os_str().is_empty() {
            return;
        }
        let norm = p.to_string_lossy().to_ascii_lowercase();
        if !dirs
            .iter()
            .any(|existing| existing.to_string_lossy().to_ascii_lowercase() == norm)
        {
            dirs.push(p);
        }
    };

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            push_unique(dir);
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = {
            let mut c = std::process::Command::new("powershell.exe");
            c.args([
                "-NoProfile",
                "-Command",
                "[Environment]::GetEnvironmentVariable('Path','User') + ';' + [Environment]::GetEnvironmentVariable('Path','Machine')",
            ]);
            use std::os::windows::process::CommandExt;
            c.creation_flags(CREATE_NO_WINDOW);
            c.output()
        } {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                for segment in text.trim().split(';') {
                    let s = segment.trim();
                    if !s.is_empty() {
                        push_unique(PathBuf::from(s));
                    }
                }
            }
        }

        if let Ok(appdata) = std::env::var("APPDATA") {
            push_unique(PathBuf::from(&appdata).join("npm"));
            push_unique(PathBuf::from(&appdata).join("Antigravity").join("bin"));
        }
        if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
            push_unique(PathBuf::from(&local_appdata).join("Programs").join("Ollama"));
            push_unique(
                PathBuf::from(&local_appdata)
                    .join("Programs")
                    .join("Antigravity IDE")
                    .join("bin"),
            );
            push_unique(PathBuf::from(&local_appdata).join("pnpm"));
        }
        if let Ok(user_profile) = std::env::var("USERPROFILE") {
            let home = PathBuf::from(&user_profile);
            push_unique(home.join(".local").join("bin"));
            push_unique(home.join(".claude").join("local"));
            push_unique(home.join(".cargo").join("bin"));
            push_unique(home.join("scoop").join("shims"));
            push_unique(home.join(".gemini").join("antigravity").join("bin"));
            push_unique(home.join(".bun").join("bin"));
        }
        push_unique(PathBuf::from(r"C:\Program Files\nodejs"));
    }

    dirs
}

/// Tìm đường dẫn thực thi cho lệnh CLI trên Windows (hỗ trợ .exe, .cmd, .bat, .ps1).
pub fn resolve_cli_executable_in_dirs(cmd: &str, search_dirs: &[PathBuf]) -> Option<PathBuf> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }

    let direct = Path::new(trimmed);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }

    let has_ext = direct.extension().is_some();

    #[cfg(target_os = "windows")]
    let exts: &[&str] = if has_ext {
        &[""]
    } else {
        &[".exe", ".cmd", ".bat", ".com", ".ps1"]
    };

    #[cfg(not(target_os = "windows"))]
    let exts: &[&str] = &[""];

    for dir in search_dirs {
        for ext in exts {
            let candidate = if ext.is_empty() {
                dir.join(trimmed)
            } else {
                dir.join(format!("{}{}", trimmed, ext))
            };
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Tìm đường dẫn thực thi cho lệnh CLI trên Windows (hỗ trợ .exe, .cmd, .bat, .ps1).
pub fn resolve_cli_executable(cmd: &str) -> Option<PathBuf> {
    let dirs = collect_search_dirs();
    resolve_cli_executable_in_dirs(cmd, &dirs)
}

pub fn detect_installed_clis() -> Vec<DetectedCli> {
    let targets = [
        (ai_providers::CLI_GEMINI, "gemini"),
        (ai_providers::CLI_CODEX, "codex"),
        (ai_providers::CLI_CLAUDE, "claude"),
        (ai_providers::CLI_OPENCODE, "opencode"),
        (ai_providers::CLI_COPILOT, "copilot"),
        (ai_providers::CLI_QWEN, "qwen"),
        (ai_providers::CLI_AGY, "agy"),
        ("ollama", "ollama"),
    ];

    let search_dirs = collect_search_dirs();

    targets
        .into_iter()
        .map(|(id, cmd)| match resolve_cli_executable_in_dirs(cmd, &search_dirs) {
            Some(path) => DetectedCli {
                id: id.to_string(),
                command: cmd.to_string(),
                available: true,
                path: path.to_string_lossy().to_string(),
            },
            None => DetectedCli {
                id: id.to_string(),
                command: cmd.to_string(),
                available: false,
                path: String::new(),
            },
        })
        .collect()
}

async fn run_cli_process(
    raw_cmd: &str,
    args: &[String],
    stdin_payload: Option<&str>,
    timeout_sec: u64,
) -> Result<String> {
    let raw_cmd_owned = raw_cmd.to_string();
    let resolved = tokio::task::spawn_blocking(move || resolve_cli_executable(&raw_cmd_owned))
        .await
        .ok()
        .flatten()
        .ok_or_else(|| {
            anyhow!(
                "Không tìm thấy lệnh CLI '{}' trong PATH. Hãy kiểm tra lại đã cài đặt hoặc điền đường dẫn đầy đủ.",
                raw_cmd
            )
        })?;

    let ext = resolved
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let mut command = if cfg!(target_os = "windows") && ext == "ps1" {
        let mut c = Command::new("powershell.exe");
        c.arg("-NoProfile")
            .arg("-ExecutionPolicy")
            .arg("Bypass")
            .arg("-File")
            .arg(&resolved)
            .args(args);
        c
    } else {
        let mut c = Command::new(&resolved);
        c.args(args);
        c
    };

    command
        .stdin(if stdin_payload.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    #[cfg(target_os = "windows")]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command.spawn().with_context(|| {
        format!(
            "Không thể khởi chạy CLI '{}' ({})",
            raw_cmd,
            resolved.display()
        )
    })?;

    if let Some(payload) = stdin_payload {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(payload.as_bytes()).await;
            let _ = stdin.shutdown().await;
        }
    }

    let wait_secs = timeout_sec.clamp(defaults::AI_TIMEOUT_MIN_SEC, defaults::AI_TIMEOUT_MAX_SEC);
    let output = tokio::time::timeout(Duration::from_secs(wait_secs), child.wait_with_output())
        .await
        .map_err(|_| anyhow!("CLI '{}' quá thời gian chờ ({}s)", raw_cmd, wait_secs))?
        .with_context(|| format!("Lỗi chờ tiến trình CLI '{}'", raw_cmd))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

    if !output.status.success() {
        let detail = if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("Mã thoát: {:?}", output.status.code())
        };
        return Err(anyhow!(
            "CLI '{}' lỗi: {}",
            raw_cmd,
            truncate_chars(&detail, CLI_ERR_MAX_CHARS)
        ));
    }

    if stdout.is_empty() && !stderr.is_empty() {
        Ok(stderr)
    } else {
        Ok(stdout)
    }
}

async fn run_with_substituted_args(
    cmd: &str,
    extra_args: Vec<String>,
    model: &str,
    full_prompt: &str,
    timeout_sec: u64,
) -> Result<String> {
    let (args, used_prompt) = substitute_cli_args(extra_args, model, full_prompt);
    let stdin = if used_prompt { None } else { Some(full_prompt) };
    run_cli_process(cmd, &args, stdin, timeout_sec).await
}

pub async fn call_cli_provider(
    config: &AiProfile,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String> {
    let full_prompt = format!("{}\n\n{}", system_prompt.trim(), user_prompt.trim());
    let timeout_sec = if config.timeout_sec == 0 {
        defaults::AI_CLI_TIMEOUT_SEC
    } else {
        config.timeout_sec
    };
    let model = config.model.trim();
    let extra_args = split_cli_args(&config.cli_args);

    if let Some(spec) = STANDARD_CLI_SPECS
        .iter()
        .find(|s| s.provider_id == config.provider.as_str())
    {
        let cmd = resolve_cli_cmd(config, spec.default_cmd);
        let mut args: Vec<String> = spec.base_args.iter().map(|s| s.to_string()).collect();
        if !model.is_empty() {
            args.push(spec.model_flag.to_string());
            args.push(model.to_string());
        }
        args.extend(extra_args);
        return run_cli_process(cmd, &args, Some(&full_prompt), timeout_sec).await;
    }

    match config.provider.as_str() {
        ai_providers::CLI_CODEX => {
            let cmd = resolve_cli_cmd(config, "codex");
            let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let out_file = std::env::temp_dir().join(format!(
                "account_mgr_codex_{}_{}.txt",
                std::process::id(),
                seq
            ));
            let out_file_str = out_file.to_string_lossy().to_string();

            let mut args = vec![
                "exec".to_string(),
                "--skip-git-repo-check".to_string(),
                "--ephemeral".to_string(),
                "--color".to_string(),
                "never".to_string(),
                "-s".to_string(),
                "read-only".to_string(),
                "-o".to_string(),
                out_file_str,
            ];
            if !model.is_empty() {
                args.push("-m".to_string());
                args.push(model.to_string());
            }
            args.extend(extra_args);
            args.push("-".to_string());

            let run_result = run_cli_process(cmd, &args, Some(&full_prompt), timeout_sec).await;
            let file_content = tokio::fs::read_to_string(&out_file).await.ok();
            let _ = tokio::fs::remove_file(&out_file).await;

            let stdout = run_result?;
            if let Some(text) = file_content {
                if !text.trim().is_empty() {
                    return Ok(text);
                }
            }
            Ok(stdout)
        }
        ai_providers::CLI_AGY => {
            let cmd = resolve_cli_cmd(config, "agy");
            if !extra_args.is_empty() {
                run_with_substituted_args(cmd, extra_args, model, &full_prompt, timeout_sec).await
            } else {
                let mut args = vec!["-p".to_string(), STDIN_JSON_INSTRUCTION.to_string()];
                if !model.is_empty() {
                    args.push("--model".to_string());
                    args.push(model.to_string());
                }
                run_cli_process(cmd, &args, Some(&full_prompt), timeout_sec).await
            }
        }
        ai_providers::CLI_CUSTOM => {
            let cmd = config.cli_command.trim();
            if cmd.is_empty() {
                return Err(anyhow!(
                    "Chưa nhập tên lệnh hoặc đường dẫn CLI (Ví dụ: opencode, ollama, python)."
                ));
            }
            run_with_substituted_args(cmd, extra_args, model, &full_prompt, timeout_sec).await
        }
        other => Err(anyhow!("Provider CLI không được hỗ trợ: {}", other)),
    }
}

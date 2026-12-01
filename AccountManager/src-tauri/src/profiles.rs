use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::constants::{defaults, paths};
use crate::db::AppSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvProfile {
    pub shortcut_name: String,
    pub profile_dir: String,
    pub theme_color: String,
    pub avatar_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedChrome {
    pub path: String,
    pub source: String,
}

/// Thông tin đã chuẩn hóa để khởi chạy Chrome (dùng chung cho mở thủ công, scanner, responder).
#[derive(Debug, Clone)]
pub struct ChromeLaunchContext {
    pub chrome_exe: String,
    pub user_data_dir: PathBuf,
}

const DEFAULT_COLORS: &[&str] = &[
    defaults::ACCOUNT_THEME_COLOR,
    "#43A047",
    "#FB8C00",
    "#E53935",
    "#8E24AA",
    "#00ACC1",
    "#D81B60",
    "#FDD835",
    "#3949AB",
    "#6D4C41",
];

/// Tìm thư mục gốc chứa `ChromeProfile` bằng cách đi ngược từ thư mục hiện tại hoặc vị trí file `.exe`.
pub fn detect_workspace_root() -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.to_path_buf());
        }
    }

    for start in candidates {
        let mut cur = Some(start.as_path());
        for _ in 0..defaults::WORKSPACE_SEARCH_MAX_DEPTH {
            if let Some(dir) = cur {
                if dir.join(paths::CHROME_PROFILE_DIR).is_dir() {
                    return dir.to_path_buf();
                }
                cur = dir.parent();
            } else {
                break;
            }
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn default_chrome_profile_dir() -> PathBuf {
    detect_workspace_root().join(paths::CHROME_PROFILE_DIR)
}

/// Giải quyết đồng thời đường dẫn `chrome.exe` và thư mục `ProfileData` từ `AppSettings`.
pub fn resolve_chrome_launch_context(settings: &AppSettings) -> Result<ChromeLaunchContext> {
    let profile_root = Path::new(&settings.chrome_profile_dir);
    let user_data_dir = profile_root.join(paths::PROFILE_DATA_DIR);
    let chrome = resolve_chrome_exe(profile_root, Some(&settings.chrome_exe_override))
        .ok_or_else(|| anyhow!("Không tìm thấy chrome.exe. Vui lòng kiểm tra mục Cài đặt."))?;
    Ok(ChromeLaunchContext {
        chrome_exe: chrome.path,
        user_data_dir,
    })
}

/// Tạo `Command` khởi chạy Chrome với bộ flag tiêu chuẩn dùng chung giữa CDP và mở thủ công.
pub fn build_chrome_command(
    chrome_exe: &str,
    user_data_dir: &Path,
    profile_dir: &str,
    debug_port: u16,
    extra_args: &[&str],
    initial_url: Option<&str>,
) -> Command {
    let mut cmd = Command::new(chrome_exe);
    cmd.arg(format!("--remote-debugging-port={}", debug_port))
        .arg(format!("--user-data-dir={}", user_data_dir.display()))
        .arg(format!("--profile-directory={}", profile_dir))
        .arg("--lang=vi")
        .arg("--no-default-browser-check")
        .arg("--no-first-run");

    for arg in extra_args {
        cmd.arg(arg);
    }

    if let Some(url) = initial_url {
        let trimmed = url.trim();
        if !trimmed.is_empty() {
            cmd.arg(trimmed);
        }
    }
    cmd
}

/// Dò đường dẫn `chrome.exe` theo thứ tự ưu tiên giống `create-profiles.ps1`:
/// 1. `ChromeProfile/chrome-path.txt`
/// 2. `<root>/chrome/chrome.exe`
/// 3. Các đường dẫn cài đặt Chrome mặc định trên Windows
pub fn resolve_chrome_exe(chrome_profile_dir: &Path, custom_override: Option<&str>) -> Option<ResolvedChrome> {
    if let Some(override_path) = custom_override {
        let trimmed = override_path.trim().trim_matches('"');
        if !trimmed.is_empty() && Path::new(trimmed).is_file() {
            return Some(ResolvedChrome {
                path: trimmed.to_string(),
                source: "Cài đặt thủ công".to_string(),
            });
        }
    }

    // 1. chrome-path.txt
    let custom_file = chrome_profile_dir.join(paths::CHROME_PATH_FILE);
    if let Ok(content) = std::fs::read_to_string(&custom_file) {
        for line in content.lines() {
            let trimmed = line.trim().trim_matches('"').trim_matches('\'');
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if Path::new(trimmed).is_file() {
                return Some(ResolvedChrome {
                    path: trimmed.to_string(),
                    source: paths::CHROME_PATH_FILE.to_string(),
                });
            }
        }
    }

    // 2. Portable chrome trong dự án
    if let Some(root) = chrome_profile_dir.parent() {
        let portable = root.join(paths::PORTABLE_CHROME_DIR).join(paths::CHROME_EXE);
        if portable.is_file() {
            return Some(ResolvedChrome {
                path: portable.to_string_lossy().to_string(),
                source: "Chrome Portable (chrome\\chrome.exe)".to_string(),
            });
        }
    }

    // 3. Đường dẫn cài đặt Windows mặc định
    let mut win_paths: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
    ];
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        win_paths.push(
            PathBuf::from(local_app_data)
                .join("Google")
                .join("Chrome")
                .join("Application")
                .join(paths::CHROME_EXE),
        );
    }

    for p in win_paths {
        if p.is_file() {
            return Some(ResolvedChrome {
                path: p.to_string_lossy().to_string(),
                source: "Chrome cài sẵn trên Windows".to_string(),
            });
        }
    }

    None
}

/// Đọc danh sách profile từ `ChromeProfile/profiles.csv`.
pub fn read_profiles_csv(chrome_profile_dir: &Path) -> Result<Vec<CsvProfile>> {
    let csv_path = chrome_profile_dir.join(paths::PROFILES_CSV);
    if !csv_path.is_file() {
        anyhow::bail!("Không tìm thấy file {}", csv_path.display());
    }

    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(&csv_path)
        .with_context(|| format!("Không thể đọc file CSV: {}", csv_path.display()))?;

    let mut profiles = Vec::new();
    for (idx, record) in reader.records().enumerate() {
        let rec = record.with_context(|| format!("Lỗi đọc dòng {} trong profiles.csv", idx + 2))?;
        let shortcut = rec.get(0).unwrap_or("").trim().to_string();
        if shortcut.is_empty() {
            continue;
        }
        let dir_raw = rec.get(1).unwrap_or("").trim();
        let profile_dir = if dir_raw.is_empty() {
            shortcut.clone()
        } else {
            dir_raw.to_string()
        };
        let color_raw = rec.get(2).unwrap_or("").trim();
        let theme_color = if color_raw.is_empty() {
            DEFAULT_COLORS[idx % DEFAULT_COLORS.len()].to_string()
        } else {
            color_raw.to_string()
        };
        let avatar_index = rec
            .get(3)
            .and_then(|s| s.trim().parse::<i32>().ok())
            .unwrap_or(
                defaults::ACCOUNT_AVATAR_BASE_INDEX + (idx as i32 % defaults::ACCOUNT_AVATAR_MODULO),
            );

        profiles.push(CsvProfile {
            shortcut_name: shortcut,
            profile_dir,
            theme_color,
            avatar_index,
        });
    }

    Ok(profiles)
}

/// Mở thủ công 1 Chrome profile để người dùng đăng nhập hoặc kiểm tra.
pub fn launch_chrome_manual(
    chrome_exe: &str,
    user_data_dir: &Path,
    profile_dir: &str,
    debug_port: u16,
    initial_url: Option<&str>,
) -> Result<()> {
    let mut cmd = build_chrome_command(
        chrome_exe,
        user_data_dir,
        profile_dir,
        debug_port,
        &["--start-maximized"],
        initial_url,
    );

    cmd.spawn()
        .with_context(|| format!("Không thể khởi chạy Chrome tại {}", chrome_exe))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_profiles_csv_from_temp_fixture() {
        let dir = std::env::temp_dir().join(format!("cmcp_profiles_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("profiles.csv"),
            "ShortcutName,ProfileDir,ThemeColor,AvatarIndex\n01 - acc1,Default,#1E88E5,27\n02 - acc2,Profile 1,,\n",
        )
        .unwrap();

        let list = read_profiles_csv(&dir).expect("should read profiles.csv");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].shortcut_name, "01 - acc1");
        assert_eq!(list[0].profile_dir, "Default");
        assert_eq!(list[0].theme_color, "#1E88E5");
        assert_eq!(list[0].avatar_index, 27);
        assert_eq!(list[1].profile_dir, "Profile 1");
        assert!(!list[1].theme_color.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

//! Các hàm tiện ích dùng chung giữa các module backend.

use chrono::Local;
use std::sync::{Mutex, MutexGuard};

/// Trả về timestamp hiện tại theo định dạng chuẩn SQLite (`YYYY-MM-DD HH:MM:SS`).
pub fn now_timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Trả về prefix LIKE cho ngày hiện tại (`YYYY-MM-DD%`).
pub fn today_like_prefix() -> String {
    format!("{}%", Local::now().format("%Y-%m-%d"))
}

/// Chuyển về chữ thường và gom nhiều khoảng trắng liên tiếp thành 1 dấu cách.
pub fn normalize_whitespace_lower(input: &str) -> String {
    input
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cắt chuỗi an toàn theo số lượng ký tự Unicode (không cắt giữa byte UTF-8).
pub fn truncate_chars(input: &str, max_chars: usize) -> String {
    input.chars().take(max_chars).collect()
}

/// Lấy MutexGuard mà không panic nếu Mutex từng bị poisoned.
pub fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

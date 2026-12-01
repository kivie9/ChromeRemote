//! Mã hóa và giải mã khóa bí mật (API Key) lưu cục bộ bằng Windows DPAPI.

#[cfg(target_os = "windows")]
use base64::Engine as _;

use crate::constants::security;

#[cfg(target_os = "windows")]
const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x01;

#[cfg(target_os = "windows")]
#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[cfg(target_os = "windows")]
#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut core::ffi::c_void,
        p_prompt_struct: *const core::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut core::ffi::c_void,
        p_prompt_struct: *const core::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
}

#[cfg(target_os = "windows")]
pub fn encrypt_secret(plain: &str) -> String {
    if plain.is_empty() || plain.starts_with(security::SECRET_DPAPI_PREFIX) {
        return plain.to_string();
    }
    let mut input_bytes = plain.as_bytes().to_vec();
    let in_blob = DataBlob {
        cb_data: u32::try_from(input_bytes.len()).unwrap_or(u32::MAX),
        pb_data: input_bytes.as_mut_ptr(),
    };
    let mut out_blob = DataBlob {
        cb_data: 0,
        pb_data: core::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            core::ptr::null(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pb_data.is_null() {
        return plain.to_string();
    }
    let encrypted_slice =
        unsafe { core::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize) };
    let encoded = base64::engine::general_purpose::STANDARD.encode(encrypted_slice);
    unsafe {
        LocalFree(out_blob.pb_data.cast());
    }
    format!("{}{}", security::SECRET_DPAPI_PREFIX, encoded)
}

#[cfg(target_os = "windows")]
pub fn decrypt_secret(stored: &str) -> String {
    let Some(b64) = stored.strip_prefix(security::SECRET_DPAPI_PREFIX) else {
        return stored.to_string();
    };
    let Ok(mut cipher_bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) else {
        return String::new();
    };
    let in_blob = DataBlob {
        cb_data: u32::try_from(cipher_bytes.len()).unwrap_or(u32::MAX),
        pb_data: cipher_bytes.as_mut_ptr(),
    };
    let mut out_blob = DataBlob {
        cb_data: 0,
        pb_data: core::ptr::null_mut(),
    };
    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };
    if ok == 0 || out_blob.pb_data.is_null() {
        return String::new();
    }
    let plain_slice =
        unsafe { core::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize) };
    let result = String::from_utf8(plain_slice.to_vec()).unwrap_or_default();
    unsafe {
        LocalFree(out_blob.pb_data.cast());
    }
    result
}

#[cfg(not(target_os = "windows"))]
pub fn encrypt_secret(plain: &str) -> String {
    plain.to_string()
}

#[cfg(not(target_os = "windows"))]
pub fn decrypt_secret(stored: &str) -> String {
    stored.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secret_round_trip_and_legacy_passthrough() {
        assert_eq!(encrypt_secret(""), "");
        assert_eq!(decrypt_secret(""), "");
        assert_eq!(decrypt_secret("legacy-plaintext-key"), "legacy-plaintext-key");

        let raw = "AIzaSyExampleSecretKey_123456";
        let enc = encrypt_secret(raw);
        #[cfg(target_os = "windows")]
        {
            assert!(enc.starts_with(security::SECRET_DPAPI_PREFIX));
            assert!(!enc.contains(raw));
            assert_eq!(encrypt_secret(&enc), enc);
        }
        assert_eq!(decrypt_secret(&enc), raw);
    }
}

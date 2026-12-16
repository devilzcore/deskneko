//! Entry in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//!
//! Opt-in only: nothing is written to the registry unless the user passes
//! `--autostart` (or removes it with `--remove-autostart`).

use std::ptr::null;

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

use crate::i18n::Lang;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "DeskNeko";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn open_run_key(status_out: &mut u32) -> Result<HKEY, u32> {
    let subkey = wide(RUN_KEY);
    let mut key: HKEY = std::ptr::null_mut();
    let mut disposition = 0u32;

    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            null(),
            &mut key,
            &mut disposition,
        )
    };

    if status != 0 {
        *status_out = status;
        return Err(status);
    }
    Ok(key)
}

pub fn set(enable: bool, lang: Lang) -> Result<String, String> {
    use crate::i18n::Msg;

    let exe = std::env::current_exe().map_err(|e| {
        Msg::AutostartExeFailed {
            error: e.to_string(),
        }
        .text(lang)
    })?;
    let mut status = 0u32;
    let key = open_run_key(&mut status)
        .map_err(|status| Msg::AutostartOpenFailed { status }.text(lang))?;
    let name = wide(VALUE_NAME);

    let result = if enable {
        // Quotes so paths with spaces survive.
        let quoted = format!("\"{}\"", exe.display());
        let data = wide(&quoted);
        let bytes: &[u8] =
            unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2) };
        let status = unsafe {
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                bytes.as_ptr(),
                bytes.len() as u32,
            )
        };
        if status == 0 {
            Ok(Msg::AutostartEnabled { path: quoted }.text(lang))
        } else {
            Err(Msg::AutostartSetFailed { status }.text(lang))
        }
    } else {
        let status = unsafe { RegDeleteValueW(key, name.as_ptr()) };
        if status == 0 || status == 2 {
            // 2 = ERROR_FILE_NOT_FOUND: it was not registered, fine.
            Ok(Msg::AutostartRemoved.text(lang))
        } else {
            Err(Msg::AutostartDeleteFailed { status }.text(lang))
        }
    };

    unsafe { RegCloseKey(key) };
    result
}

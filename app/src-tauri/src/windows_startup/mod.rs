//! "Start with Windows" toggle, isolated like `explorer_drive`.
//!
//! Windows only. Enabling writes one per-user registry value:
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\TeleStash`
//! = `"<current exe>" --autostart`, plus the matching StartupApproved
//! value Task Manager uses, so a previous Task Manager "Disabled"
//! does not silently keep the app from launching. Disabling removes
//! both values. Nothing is written until the user turns the toggle
//! on, so the default is off. Registry access is native UTF-16
//! through windows-sys (one added feature, no new crate), never
//! reg.exe text, so non-ASCII profile paths survive exactly. No
//! capability change: the frontend only calls the two commands
//! below.
//!
//! A launch carrying `--autostart` starts with the main window
//! hidden in the tray. `configure_context` sets that before Tauri
//! creates the window, so there is no flash on screen.

use serde::Serialize;
use tauri::Manager;

pub const AUTOSTART_ARG: &str = "--autostart";

#[derive(Debug, Serialize, Clone, Copy)]
pub struct StartupStatus {
    pub supported: bool,
    pub enabled: bool,
}

/// True only for a Windows launch carrying `--autostart`.
pub fn launched_from_autostart() -> bool {
    #[cfg(windows)]
    {
        std::env::args_os().any(|arg| arg == AUTOSTART_ARG)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Hide the main window before creation on an autostart launch.
/// Call in `run()` right after the context is built, before the
/// builder runs. A normal launch is untouched.
pub fn configure_context<R: tauri::Runtime>(context: &mut tauri::Context<R>) {
    if !launched_from_autostart() {
        return;
    }
    let windows = &mut context.config_mut().app.windows;
    let index = windows
        .iter()
        .position(|window| window.label == "main")
        .unwrap_or(0);
    if let Some(window) = windows.get_mut(index) {
        window.visible = false;
    }
}

/// Single-instance callback gate: a second `--autostart` launch
/// (for example Windows sign-in while the app is already running)
/// must stay in the tray; any other second launch opens the window.
pub fn should_show_on_second_launch(args: &[String]) -> bool {
    #[cfg(windows)]
    {
        !args.iter().any(|arg| arg == AUTOSTART_ARG)
    }
    #[cfg(not(windows))]
    {
        let _ = args;
        true
    }
}

/// After tray setup on an autostart launch: stay hidden when the
/// tray exists; if the tray failed, show the window instead of
/// leaving an invisible process with no way to open it.
pub fn apply_startup_visibility(app: &tauri::AppHandle, tray_ready: bool) -> Result<(), String> {
    if !launched_from_autostart() {
        return Ok(());
    }
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "The main window is unavailable".to_string())?;
    if tray_ready {
        window.hide().map_err(|error| error.to_string())
    } else {
        window.show().map_err(|error| error.to_string())?;
        window.set_focus().map_err(|error| error.to_string())
    }
}

// ---- Pure helpers (unit-tested on every platform) ----

#[cfg(windows)]
#[derive(Debug, Clone, PartialEq, Eq)]
struct RegistryValue {
    kind: u32,
    bytes: Vec<u8>,
}

/// StartupApproved blob: first byte 0x02/0x06 = enabled, 0x03 =
/// disabled in Task Manager / Settings. No value means enabled.
#[cfg(any(windows, test))]
fn approved_enabled(bytes: Option<&[u8]>) -> bool {
    match bytes {
        None => true,
        Some([first, ..]) => *first == 0x02 || *first == 0x06,
        Some([]) => false,
    }
}

/// Is this an approval blob Windows itself would have written?
/// Anything else under our name is left alone.
#[cfg(any(windows, test))]
fn approved_is_ours(bytes: &[u8]) -> bool {
    bytes.len() == 12 && matches!(bytes[0], 0x02 | 0x03 | 0x06)
}

#[cfg(any(windows, test))]
fn normalize_command(command: &str) -> String {
    command.trim().to_lowercase()
}

/// Decode a REG_SZ/REG_EXPAND_SZ payload (UTF-16LE, usually
/// NUL-terminated). Non-ASCII paths must survive exactly; this is
/// why the registry is read natively instead of via reg.exe text,
/// which Windows prints in the console code page.
#[cfg(any(windows, test))]
fn decode_registry_string(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    String::from_utf16_lossy(&units)
        .trim_end_matches('\0')
        .to_string()
}

#[cfg(any(windows, test))]
fn encode_registry_string(value: &str) -> Vec<u8> {
    value
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Is this Run value one of ours (current or a stale install path),
/// as opposed to a foreign entry that happens to share the name?
#[cfg(any(windows, test))]
fn command_is_ours(data: &str, expected: &str) -> bool {
    let data = normalize_command(data);
    if data == normalize_command(expected) {
        return true;
    }
    if !data.ends_with(AUTOSTART_ARG) {
        return false;
    }
    let exe = data
        .trim_end_matches(AUTOSTART_ARG)
        .trim()
        .trim_matches('"');
    let base = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    matches!(
        base,
        "tele stash.exe"
            | "tele-stash.exe"
            | "telestash.exe"
            | "telegram drive.exe"
            | "telegram-drive.exe"
    )
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_BINARY,
        REG_EXPAND_SZ, REG_SZ, RRF_NOEXPAND, RRF_RT_ANY,
    };

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED_KEY: &str =
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const VALUE_NAME: &str = "TeleStash";
    const APPROVED_ENABLED: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn query(key: &str) -> Result<Option<RegistryValue>, String> {
        let key_w = wide(key);
        let name_w = wide(VALUE_NAME);
        // Size first, then data; retry if the value grew between
        // the two calls. Native UTF-16 throughout: a profile path
        // with non-ASCII characters must read back exactly.
        for _ in 0..4 {
            let mut kind = 0u32;
            let mut size = 0u32;
            // SAFETY: both wide strings are NUL-terminated and live
            // for the call; null data with size out is the
            // documented size-query form.
            let status = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    key_w.as_ptr(),
                    name_w.as_ptr(),
                    RRF_RT_ANY | RRF_NOEXPAND,
                    &mut kind,
                    std::ptr::null_mut(),
                    &mut size,
                )
            };
            if status == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            if status != ERROR_SUCCESS {
                return Err(format!(
                    "Could not read the startup entry (Windows error {status})."
                ));
            }
            let mut bytes = vec![0u8; size as usize];
            let mut capacity = size;
            // SAFETY: bytes has capacity `capacity` bytes; the API
            // writes at most that many and reports the real size.
            let status = unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    key_w.as_ptr(),
                    name_w.as_ptr(),
                    RRF_RT_ANY | RRF_NOEXPAND,
                    &mut kind,
                    bytes.as_mut_ptr().cast::<c_void>(),
                    &mut capacity,
                )
            };
            if status == ERROR_MORE_DATA {
                continue;
            }
            if status == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            if status != ERROR_SUCCESS {
                return Err(format!(
                    "Could not read the startup entry (Windows error {status})."
                ));
            }
            bytes.truncate(capacity as usize);
            return Ok(Some(RegistryValue { kind, bytes }));
        }
        Err("Could not read the startup entry.".to_string())
    }

    fn add(key: &str, value: &RegistryValue) -> Result<(), String> {
        let key_w = wide(key);
        let name_w = wide(VALUE_NAME);
        // SAFETY: wide strings are NUL-terminated; bytes/length
        // describe the value payload exactly.
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key_w.as_ptr(),
                name_w.as_ptr(),
                value.kind,
                value.bytes.as_ptr().cast::<c_void>(),
                value.bytes.len() as u32,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!(
                "Could not write the startup entry (Windows error {status})."
            ))
        }
    }

    fn delete(key: &str) -> Result<(), String> {
        if query(key)?.is_none() {
            return Ok(());
        }
        let key_w = wide(key);
        let name_w = wide(VALUE_NAME);
        // SAFETY: wide strings are NUL-terminated and live for
        // the call.
        let status =
            unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key_w.as_ptr(), name_w.as_ptr()) };
        if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(format!(
                "Could not remove the startup entry (Windows error {status})."
            ))
        }
    }

    fn restore(key: &str, previous: &Option<RegistryValue>) {
        let result = match previous {
            Some(value) => add(key, value),
            None => delete(key),
        };
        if let Err(error) = result {
            log::warn!("Could not roll back the startup entry in {key}: {error}");
        }
    }

    fn expected_command() -> Result<String, String> {
        let exe = std::env::current_exe()
            .map_err(|error| format!("Could not find the Tele Stash program file: {error}"))?;
        let exe = exe.to_str().ok_or_else(|| {
            "The Tele Stash program path cannot be stored in the startup entry.".to_string()
        })?;
        Ok(format!("\"{exe}\" {AUTOSTART_ARG}"))
    }

    fn run_command(value: &RegistryValue) -> Option<String> {
        if value.kind == REG_SZ || value.kind == REG_EXPAND_SZ {
            Some(decode_registry_string(&value.bytes))
        } else {
            None
        }
    }

    pub fn status() -> Result<StartupStatus, String> {
        let expected = expected_command()?;
        let enabled = match query(RUN_KEY)? {
            Some(run) => {
                run_command(&run).is_some_and(|command| {
                    normalize_command(&command) == normalize_command(&expected)
                }) && approved_enabled(query(APPROVED_KEY)?.as_ref().map(|v| v.bytes.as_slice()))
            }
            None => false,
        };
        Ok(StartupStatus {
            supported: true,
            enabled,
        })
    }

    pub fn set(enabled: bool) -> Result<StartupStatus, String> {
        let expected = expected_command()?;
        let previous_run = query(RUN_KEY)?;
        let previous_approved = query(APPROVED_KEY)?;
        if let Some(run) = &previous_run {
            let ours =
                run_command(run).is_some_and(|command| command_is_ours(&command, &expected));
            if !ours {
                return Err(
                    "A different program already uses the TeleStash startup entry; \
                     it was left unchanged."
                        .to_string(),
                );
            }
        }
        if let Some(approved) = &previous_approved {
            if approved.kind != REG_BINARY || !approved_is_ours(&approved.bytes) {
                return Err(
                    "A different program already uses the TeleStash startup entry; \
                     it was left unchanged."
                        .to_string(),
                );
            }
        }

        let result = if enabled {
            // Approved first: if the Run write then fails, rollback
            // restores both, and no half-enabled entry can launch.
            add(
                APPROVED_KEY,
                &RegistryValue {
                    kind: REG_BINARY,
                    bytes: APPROVED_ENABLED.to_vec(),
                },
            )
            .and_then(|()| {
                add(
                    RUN_KEY,
                    &RegistryValue {
                        kind: REG_SZ,
                        bytes: encode_registry_string(&expected),
                    },
                )
            })
            .and_then(|()| {
                if status()?.enabled {
                    Ok(())
                } else {
                    Err("The startup entry could not be verified.".to_string())
                }
            })
        } else {
            delete(RUN_KEY)
                .and_then(|()| delete(APPROVED_KEY))
                .and_then(|()| {
                    if query(RUN_KEY)?.is_none() && query(APPROVED_KEY)?.is_none() {
                        Ok(())
                    } else {
                        Err("The startup entry could not be removed.".to_string())
                    }
                })
        };

        if let Err(error) = result {
            restore(RUN_KEY, &previous_run);
            restore(APPROVED_KEY, &previous_approved);
            return Err(error);
        }
        status()
    }
}

#[tauri::command]
pub async fn cmd_windows_startup_status() -> Result<StartupStatus, String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(windows_impl::status)
            .await
            .map_err(|error| error.to_string())?
    }
    #[cfg(not(windows))]
    {
        Ok(StartupStatus {
            supported: false,
            enabled: false,
        })
    }
}

#[tauri::command]
pub async fn cmd_windows_startup_set(enabled: bool) -> Result<StartupStatus, String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || windows_impl::set(enabled))
            .await
            .map_err(|error| error.to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("Start with Windows is available on Windows only".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_string_round_trips_non_ascii_path() {
        let command = "\"C:\\Users\\সামি\\AppData\\Local\\Tele Stash\\Tele Stash.exe\" --autostart";
        let bytes = encode_registry_string(command);
        assert_eq!(decode_registry_string(&bytes), command);
    }

    #[test]
    fn approved_states() {
        assert!(approved_enabled(None));
        assert!(approved_enabled(Some(&[0x02, 0, 0, 0])));
        assert!(approved_enabled(Some(&[0x06, 0, 0, 0])));
        assert!(!approved_enabled(Some(&[0x03, 0, 0, 0])));
        assert!(!approved_enabled(Some(&[])));
        assert!(approved_is_ours(&[0x03; 12]));
        assert!(!approved_is_ours(&[0x03; 4]));
        assert!(!approved_is_ours(&[0x09; 12]));
    }

    #[test]
    fn recognizes_current_and_stale_entries_but_not_foreign() {
        let expected = "\"C:\\Apps\\Tele Stash\\Tele Stash.exe\" --autostart";
        assert!(command_is_ours(expected, expected));
        assert!(command_is_ours(
            "\"D:\\Old\\TeleStash.exe\" --autostart",
            expected
        ));
        assert!(command_is_ours(
            "\"D:\\Old\\telegram-drive.exe\" --autostart",
            expected
        ));
        assert!(!command_is_ours(
            "\"C:\\Other\\Other.exe\" --autostart",
            expected
        ));
        assert!(!command_is_ours(
            "\"C:\\Other\\app.exe\" --autostart",
            expected
        ));
        assert!(!command_is_ours(
            "\"C:\\Apps\\Tele Stash\\Tele Stash.exe\"",
            expected
        ));
    }
}

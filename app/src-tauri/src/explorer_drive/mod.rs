//! Add Tele Stash as a Windows Explorer drive (WebDAV), one click.
//! Isolated module: no engine code is touched. Wiring is two lines in
//! lib.rs (mod declaration + two command names in generate_handler!).
//!
//! Flow: status check -> if BasicAuthLevel != 2, apply elevated fixes and
//! report restart_required -> after restart, pressing again maps the drive.

use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct ExplorerDriveStatus {
    pub supported: bool,
    pub webclient_running: bool,
    pub basic_auth_level: Option<u32>,
    pub restart_required: bool,
    pub mapped_letter: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ExplorerDriveResult {
    pub restart_required: bool,
    pub mapped_letter: Option<String>,
    pub message: String,
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use std::process::Command;

    const DRIVE_ICON: &[u8] = include_bytes!("drive.ico");

    fn run(cmd: &str, args: &[&str]) -> (bool, String) {
        match Command::new(cmd).args(args).output() {
            Ok(out) => (
                out.status.success(),
                String::from_utf8_lossy(&out.stdout).to_string()
                    + &String::from_utf8_lossy(&out.stderr),
            ),
            Err(e) => (false, e.to_string()),
        }
    }

    pub fn basic_auth_level() -> Option<u32> {
        let (ok, out) = run(
            "reg",
            &[
                "query",
                r"HKLM\SYSTEM\CurrentControlSet\Services\WebClient\Parameters",
                "/v",
                "BasicAuthLevel",
            ],
        );
        if !ok {
            return None;
        }
        out.split_whitespace()
            .last()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
    }

    pub fn file_size_limit() -> Option<u32> {
        let (ok, out) = run(
            "reg",
            &[
                "query",
                r"HKLM\SYSTEM\CurrentControlSet\Services\WebClient\Parameters",
                "/v",
                "FileSizeLimitInBytes",
            ],
        );
        if !ok {
            return None;
        }
        out.split_whitespace()
            .last()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
    }

    pub fn webclient_running() -> bool {
        let (_, out) = run("sc", &["query", "WebClient"]);
        out.contains("RUNNING")
    }

    fn free_letter() -> Option<char> {
        let (_, drives) = run("fsutil", &["fsinfo", "drives"]);
        let (_, mapped) = run("net", &["use"]);
        for letter in ['T','S','R','Q','P','O','N','M','L','K','J','I','H','G','F','E','D','U','V','W','X','Y','Z'] {
            let tag = format!("{letter}:");
            if !drives.contains(&tag) && !mapped.contains(&tag) {
                return Some(letter);
            }
        }
        None
    }

    fn mapped_letter(_url: &str) -> Option<String> {
        let (_, out) = run("net", &["use"]);
        // net use prints the UNC form \\127.0.0.1@8551\dav\<token>
        for line in out.lines() {
            if line.contains("127.0.0.1@") && line.contains(r"\dav\") {
                for word in line.split_whitespace() {
                    if word.len() == 2 && word.ends_with(':') {
                        return Some(word.to_string());
                    }
                }
            }
        }
        None
    }

    pub fn status(url: Option<&str>) -> ExplorerDriveStatus {
        let level = basic_auth_level();
        ExplorerDriveStatus {
            supported: true,
            webclient_running: webclient_running(),
            basic_auth_level: level,
            restart_required: level != Some(2),
            mapped_letter: mapped_letter(url.unwrap_or("")),
        }
    }

    /// Elevated one-time fixes: WebClient Automatic + start, BasicAuthLevel=2.
    /// One UAC prompt. Returns Err with the script output on failure.
    fn apply_elevated_fixes() -> Result<(), String> {
        let script = r#"
$ErrorActionPreference = 'Stop'
sc.exe config WebClient start= auto | Out-Null
try { Restart-Service WebClient -Force } catch { try { Start-Service WebClient } catch {} }
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\WebClient\Parameters' -Name BasicAuthLevel -Value 2 -Type DWord
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\WebClient\Parameters' -Name FileSizeLimitInBytes -Value 4294967295 -Type DWord
"#;
        // UTF-16LE base64 for -EncodedCommand: no temp file to tamper with,
        // no quoting problems with spaces or apostrophes in paths/names.
        let utf16: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let encoded = base64_encode(&utf16);
        let inner = format!(
            "Start-Process powershell -Verb RunAs -Wait -ArgumentList '-NoProfile','-EncodedCommand','{encoded}'"
        );
        let (ok, out) = run("powershell", &["-NoProfile", "-Command", &inner]);
        if ok && basic_auth_level() == Some(2) {
            Ok(())
        } else {
            Err(format!("Setup was not completed. {out}"))
        }
    }

    fn base64_encode(data: &[u8]) -> String {
        const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in data.chunks(3) {
            let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
            out.push(TABLE[(b[0] >> 2) as usize] as char);
            out.push(TABLE[(((b[0] & 3) << 4) | (b[1] >> 4)) as usize] as char);
            out.push(if chunk.len() > 1 { TABLE[(((b[1] & 15) << 2) | (b[2] >> 6)) as usize] as char } else { '=' });
            out.push(if chunk.len() > 2 { TABLE[(b[2] & 63) as usize] as char } else { '=' });
        }
        out
    }

    fn install_drive_icon(app: &tauri::AppHandle, letter: char) -> Result<(), String> {
        use tauri::Manager;
        let dir = app
            .path()
            .app_data_dir()
            .map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let icon = dir.join("drive.ico");
        std::fs::write(&icon, DRIVE_ICON).map_err(|e| e.to_string())?;
        // Per-user drive icon + label, no elevation needed.
        let base = format!(
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\DriveIcons\{letter}"
        );
        let (ok_icon, _) = run(
            "reg",
            &[
                "add",
                &format!(r"{base}\DefaultIcon"),
                "/ve",
                "/d",
                &icon.to_string_lossy(),
                "/f",
            ],
        );
        let (ok_label, _) = run(
            "reg",
            &[
                "add",
                &format!(r"{base}\DefaultLabel"),
                "/ve",
                "/d",
                "Tele Stash",
                "/f",
            ],
        );
        if !ok_icon || !ok_label {
            return Err("Drive added, but its name/logo could not be set".to_string());
        }
        run("ie4uinit.exe", &["-show"]);
        Ok(())
    }

    pub fn add(app: &tauri::AppHandle, url: &str) -> Result<ExplorerDriveResult, String> {
        if !url.starts_with("http://127.0.0.1:") {
            return Err("Invalid connection link".to_string());
        }
        if let Some(letter) = mapped_letter(url) {
            let _ = install_drive_icon(app, letter.chars().next().unwrap_or('T'));
            return Ok(ExplorerDriveResult {
                restart_required: false,
                mapped_letter: Some(letter.clone()),
                message: format!("Tele Stash is already added as {letter}"),
            });
        }
        let level_before = basic_auth_level();
        if level_before != Some(2)
            || !webclient_running()
            || file_size_limit() != Some(u32::MAX)
        {
            apply_elevated_fixes()?;
            if level_before != Some(2) {
                return Ok(ExplorerDriveResult {
                    restart_required: true,
                    mapped_letter: None,
                    message: "Setup done. Restart your PC, then press Add Drive again."
                        .to_string(),
                });
            }
        }
        let letter = free_letter().ok_or("No free drive letter found")?;
        let (ok, out) = run(
            "net",
            &["use", &format!("{letter}:"), url, "/persistent:yes"],
        );
        if !ok {
            return Err(format!("Windows could not add the drive. {out}"));
        }
        let icon_note = match install_drive_icon(app, letter) {
            Ok(()) => String::new(),
            Err(_) => " (name/logo could not be set)".to_string(),
        };
        Ok(ExplorerDriveResult {
            restart_required: false,
            mapped_letter: Some(format!("{letter}:")),
            message: format!("Tele Stash added to Explorer as {letter}:{icon_note}"),
        })
    }
}

#[tauri::command]
pub async fn cmd_explorer_drive_status(
    url: Option<String>,
) -> Result<ExplorerDriveStatus, String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || {
            windows_impl::status(url.as_deref())
        })
        .await
        .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Ok(ExplorerDriveStatus {
            supported: false,
            webclient_running: false,
            basic_auth_level: None,
            restart_required: false,
            mapped_letter: None,
        })
    }
}

/// `url` is a fresh WebDAV connection link from cmd_regenerate_webdav_token.
#[tauri::command]
pub async fn cmd_explorer_drive_add(
    url: String,
    app: tauri::AppHandle,
) -> Result<ExplorerDriveResult, String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || windows_impl::add(&app, &url))
            .await
            .map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = (url, app);
        Err("Explorer drive is available on Windows only".to_string())
    }
}

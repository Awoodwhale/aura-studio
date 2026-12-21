//! Zero-friction automatic downloader, verifier, elevated installer, signed module deployer,
//! and 1-click uninstaller for the optional official PawnIO driver (`namazso/PawnIO`).
//!
//! Uses only `std`, `serde_json`, `windows` (already enabled features), and inbox Windows tools
//! (`curl.exe`, `tar.exe`, `powershell.exe`) with `CREATE_NO_WINDOW` so zero extra crates are
//! required and zero console windows flash.
//!
//! Security & safety invariants:
//! - Never runs unless the user explicitly enables PawnIO or clicks Install/Uninstall.
//! - Verifies downloaded `PawnIO_setup.exe` file size (`100 KiB..20 MiB`), PE `MZ` header, and
//!   Windows Authenticode signature (`Status == 'Valid'`) before launching elevated UAC setup.
//! - Always deletes temporary installer and archive files from `%TEMP%\AuraStudio\pawnio-install\`
//!   via an RAII cleanup guard.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::Read;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, ERROR_CANCELLED, GetLastError, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE, RegCloseKey,
    RegOpenKeyExW, RegQueryValueExW,
};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

use crate::telemetry::pawnio::{self, MODULE_AMD_FAMILY17, MODULE_INTEL_MSR, MODULE_LPC_IO};

/// Official GitHub latest release download URL for the signed PawnIO installer.
pub const PAWNIO_SETUP_URL: &str =
    "https://github.com/namazso/PawnIO.Setup/releases/latest/download/PawnIO_setup.exe";

/// Official GitHub REST API endpoint for the latest signed PawnIO modules release.
pub const PAWNIO_MODULES_API_URL: &str =
    "https://api.github.com/repos/namazso/PawnIO.Modules/releases/latest";

/// Deterministic fallback ZIP archive URL if GitHub API rate-limits or fails to resolve.
pub const PAWNIO_MODULES_FALLBACK_URL: &str =
    "https://github.com/namazso/PawnIO.Modules/releases/download/0.2.12/release_0_2_12.zip";

const PAWNIO_DEFAULT_UNINSTALLER: &str = r"C:\Program Files\PawnIO\uninstall.exe";
const PAWNIO_DEFAULT_SETUP: &str = r"C:\Program Files\PawnIO\PawnIO_setup.exe";

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MIN_INSTALLER_BYTES: u64 = 100 * 1024;
const MAX_INSTALLER_BYTES: u64 = 20 * 1024 * 1024;
const MIN_MODULE_BYTES: u64 = 65;
const MAX_MODULE_BYTES: u64 = 2 * 1024 * 1024;
const ELEVATED_WAIT_TIMEOUT_MS: u32 = 5 * 60 * 1000;

const REQUIRED_MODULE_NAMES: &[&str] = &[MODULE_AMD_FAMILY17, MODULE_INTEL_MSR, MODULE_LPC_IO];

/// Live progress stage for background PawnIO installation or uninstallation.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum PawnIoInstallStage {
    #[default]
    Idle,
    DownloadingDriver,
    InstallingDriver,
    DownloadingModules,
    Uninstalling,
    Failed(String),
}

impl PawnIoInstallStage {
    /// Returns `true` while a download, elevated install, module deploy, or uninstall is active.
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::DownloadingDriver
                | Self::InstallingDriver
                | Self::DownloadingModules
                | Self::Uninstalling
        )
    }
}

/// Structured error returned by PawnIO setup / uninstall routines so UI can distinguish
/// UAC cancellation from network, verification, or process errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PawnIoSetupError {
    Cancelled,
    Message(String),
}

impl fmt::Display for PawnIoSetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => write!(f, "Administrator UAC elevation was cancelled by the user"),
            Self::Message(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for PawnIoSetupError {}

// ---------------------------------------------------------------------------
// Installation & Module Presence Checks (Pure File Stat, Zero DLL Loading)
// ---------------------------------------------------------------------------

/// Returns `true` when `PawnIOLib.dll` or the standard PawnIO uninstaller exists on disk.
pub fn is_driver_installed() -> bool {
    pawnio::find_dll_path().is_some() || Path::new(PAWNIO_DEFAULT_UNINSTALLER).is_file()
}

/// Returns `true` when `LpcIO.bin` and at least one CPU sensor module (`AMDFamily17.bin` or
/// `IntelMSR.bin`) exist in Aura Studio's PawnIO module search directories.
pub fn has_required_modules() -> bool {
    pawnio::find_module_path(MODULE_LPC_IO).is_some()
        && (pawnio::find_module_path(MODULE_AMD_FAMILY17).is_some()
            || pawnio::find_module_path(MODULE_INTEL_MSR).is_some())
}

/// Returns `true` when either the PawnIO driver or required signed `.bin` modules are missing.
pub fn needs_auto_install() -> bool {
    !is_driver_installed() || !has_required_modules()
}

// ---------------------------------------------------------------------------
// Pure Helpers (Unit-Tested Offline Without Network or Subprocesses)
// ---------------------------------------------------------------------------

/// Parse the Windows Internet Settings `ProxyServer` registry value into a curl-compatible
/// proxy URL (e.g. `"http://127.0.0.1:7890"`).
///
/// Supports plain `"host:port"`, explicit scheme `"http://host:port"`, and semicolon-delimited
/// multi-protocol maps such as `"http=127.0.0.1:7890;https=127.0.0.1:7890"`.
pub fn parse_proxy_server_reg(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let selected = if trimmed.contains('=') {
        let mut https_entry: Option<&str> = None;
        let mut http_entry: Option<&str> = None;
        let mut socks_entry: Option<&str> = None;
        let mut fallback_entry: Option<&str> = None;

        for part in trimmed.split(';') {
            let entry = part.trim();
            if entry.is_empty() {
                continue;
            }
            let Some((proto, addr)) = entry.split_once('=') else {
                continue;
            };
            let proto = proto.trim().to_ascii_lowercase();
            let addr = addr.trim();
            if addr.is_empty() {
                continue;
            }
            match proto.as_str() {
                "https" => https_entry = Some(addr),
                "http" => http_entry = Some(addr),
                "socks" | "socks5" => socks_entry = Some(addr),
                _ => {
                    if fallback_entry.is_none() {
                        fallback_entry = Some(addr);
                    }
                }
            }
        }

        if let Some(addr) = https_entry.or(http_entry) {
            format_proxy_url(addr, "http://")
        } else if let Some(addr) = socks_entry {
            format_proxy_url(addr, "socks5://")
        } else {
            fallback_entry.and_then(|addr| format_proxy_url(addr, "http://"))
        }
    } else {
        format_proxy_url(trimmed, "http://")
    };

    selected
}

fn format_proxy_url(raw_addr: &str, default_scheme: &str) -> Option<String> {
    let addr = raw_addr.trim();
    if addr.is_empty() || addr.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let lower = addr.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("socks4://")
        || lower.starts_with("socks5://")
        || lower.starts_with("socks5h://")
    {
        Some(addr.to_string())
    } else {
        Some(format!("{default_scheme}{addr}"))
    }
}

/// Extract the first `.zip` asset `browser_download_url` from a GitHub release API JSON payload,
/// falling back to `PAWNIO_MODULES_FALLBACK_URL` if parsing fails or no `.zip` asset is found.
pub fn extract_zip_url_from_release_json(json_str: &str) -> String {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(json_str) {
        if let Some(assets) = value.get("assets").and_then(|a| a.as_array()) {
            for asset in assets {
                if let Some(url) = asset.get("browser_download_url").and_then(|u| u.as_str()) {
                    let trimmed = url.trim();
                    if trimmed.starts_with("https://")
                        && trimmed.to_ascii_lowercase().ends_with(".zip")
                    {
                        return trimmed.to_string();
                    }
                }
            }
        }
    }
    PAWNIO_MODULES_FALLBACK_URL.to_string()
}

/// Validate that a binary buffer begins with the Windows PE/MZ magic header (`b"MZ"`).
pub fn validate_pe_header(bytes: &[u8]) -> bool {
    bytes.len() >= 2 && bytes[0] == b'M' && bytes[1] == b'Z'
}

// ---------------------------------------------------------------------------
// RAII Guards & System Tool Paths
// ---------------------------------------------------------------------------

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(path: PathBuf) -> Result<Self, PawnIoSetupError> {
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(|e| {
            PawnIoSetupError::Message(format!("Failed to create temporary directory: {e}"))
        })?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct OwnedProcessHandle(HANDLE);

impl Drop for OwnedProcessHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() && !self.0.0.is_null() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn to_wide_nul_str(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn to_wide_nul_path(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn system32_tool(rel_path: &str, fallback_name: &str) -> PathBuf {
    if let Some(root) = std::env::var_os("SystemRoot") {
        let candidate = PathBuf::from(root).join("System32").join(rel_path);
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from(fallback_name)
}

fn pawnio_temp_root() -> PathBuf {
    std::env::temp_dir()
        .join("AuraStudio")
        .join("pawnio-install")
}

fn target_modules_dir() -> Result<PathBuf, PawnIoSetupError> {
    let app_data = std::env::var_os("APPDATA").ok_or_else(|| {
        PawnIoSetupError::Message("APPDATA environment variable is unavailable".to_string())
    })?;
    Ok(PathBuf::from(app_data)
        .join("AuraStudio")
        .join("pawnio")
        .join("modules"))
}

// ---------------------------------------------------------------------------
// Proxy-Resilient HTTPS Downloader (`curl.exe` + Windows ProxyServer Fallback)
// ---------------------------------------------------------------------------

fn has_env_proxy() -> bool {
    for key in [
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
        if std::env::var(key)
            .ok()
            .is_some_and(|v| !v.trim().is_empty())
        {
            return true;
        }
    }
    false
}

/// Read `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ProxyServer`
/// regardless of `ProxyEnable` so local proxy ports (e.g. `127.0.0.1:7890`) work automatically
/// as a fallback when direct GitHub access fails.
fn read_windows_registry_proxy() -> Option<String> {
    const SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
    const VALUE: &str = "ProxyServer";

    unsafe {
        let wide_subkey = to_wide_nul_str(SUBKEY);
        let wide_val = to_wide_nul_str(VALUE);
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(wide_subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_err()
        {
            return None;
        }

        let mut val_type = REG_VALUE_TYPE::default();
        let mut byte_len: u32 = 0;
        let query_ok = RegQueryValueExW(
            hkey,
            PCWSTR(wide_val.as_ptr()),
            None,
            Some(&mut val_type),
            None,
            Some(&mut byte_len),
        )
        .is_ok();

        let raw_value = if query_ok
            && (val_type == REG_SZ || val_type == REG_EXPAND_SZ)
            && byte_len >= 2
            && byte_len <= 4096
        {
            let mut raw = vec![0u8; byte_len as usize];
            let mut actual_len = byte_len;
            if RegQueryValueExW(
                hkey,
                PCWSTR(wide_val.as_ptr()),
                None,
                Some(&mut val_type),
                Some(raw.as_mut_ptr()),
                Some(&mut actual_len),
            )
            .is_ok()
            {
                let u16_count = (actual_len as usize) / 2;
                let mut wide = Vec::with_capacity(u16_count);
                for chunk in raw[..u16_count * 2].chunks_exact(2) {
                    wide.push(u16::from_le_bytes([chunk[0], chunk[1]]));
                }
                let trim_len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
                Some(OsString::from_wide(&wide[..trim_len]).to_string_lossy().into_owned())
            } else {
                None
            }
        } else {
            None
        };

        let _ = RegCloseKey(hkey);
        raw_value.as_deref().and_then(parse_proxy_server_reg)
    }
}

fn run_curl_hidden(extra_args: &[&str], url: &str, dest: Option<&Path>) -> Result<Vec<u8>, String> {
    let curl = system32_tool("curl.exe", "curl.exe");
    let mut cmd = Command::new(curl);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args(extra_args);
    cmd.args([
        "-fsSL",
        "--retry",
        "2",
        "--connect-timeout",
        "10",
        "--max-time",
        "60",
    ]);
    if let Some(out_path) = dest {
        cmd.arg("-o").arg(out_path);
    }
    cmd.arg(url);

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to launch curl.exe: {e}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let code = output.status.code().unwrap_or(-1);
        if stderr.is_empty() {
            Err(format!("curl.exe exited with status {code}"))
        } else {
            Err(format!("curl.exe failed ({code}): {stderr}"))
        }
    }
}

/// Download a file over HTTPS using Windows inbox `curl.exe` (`CREATE_NO_WINDOW`), automatically
/// falling back to the Windows Internet Settings `ProxyServer` registry entry if direct download
/// fails and no `HTTPS_PROXY`/`HTTP_PROXY` environment variable is set.
pub fn download_file(url: &str, dest: &Path) -> Result<(), PawnIoSetupError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            PawnIoSetupError::Message(format!("Failed to prepare download folder: {e}"))
        })?;
    }
    let _ = fs::remove_file(dest);

    match run_curl_hidden(&[], url, Some(dest)) {
        Ok(_) => Ok(()),
        Err(first_err) => {
            let _ = fs::remove_file(dest);
            if !has_env_proxy() {
                if let Some(proxy) = read_windows_registry_proxy() {
                    log::info!(
                        "Direct download failed for {url}; retrying via registry proxy {proxy}"
                    );
                    match run_curl_hidden(&["--proxy", &proxy], url, Some(dest)) {
                        Ok(_) => return Ok(()),
                        Err(proxy_err) => {
                            let _ = fs::remove_file(dest);
                            return Err(PawnIoSetupError::Message(format!(
                                "Download failed (direct: {first_err}; proxy {proxy}: {proxy_err})"
                            )));
                        }
                    }
                }
            }
            Err(PawnIoSetupError::Message(format!(
                "Download failed: {first_err}"
            )))
        }
    }
}

fn fetch_text(url: &str) -> Result<String, String> {
    let header_args = ["-H", "User-Agent: AuraStudio/1.0"];
    match run_curl_hidden(&header_args, url, None) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(first_err) => {
            if !has_env_proxy() {
                if let Some(proxy) = read_windows_registry_proxy() {
                    let proxy_args = ["-H", "User-Agent: AuraStudio/1.0", "--proxy", &proxy];
                    if let Ok(bytes) = run_curl_hidden(&proxy_args, url, None) {
                        return Ok(String::from_utf8_lossy(&bytes).into_owned());
                    }
                }
            }
            Err(first_err)
        }
    }
}

// ---------------------------------------------------------------------------
// Binary Integrity & Windows Authenticode Signature Verification
// ---------------------------------------------------------------------------

fn verify_downloaded_installer(path: &Path) -> Result<(), PawnIoSetupError> {
    let meta = fs::metadata(path).map_err(|e| {
        PawnIoSetupError::Message(format!("Failed to inspect downloaded installer: {e}"))
    })?;
    let size = meta.len();
    if size <= MIN_INSTALLER_BYTES || size >= MAX_INSTALLER_BYTES {
        return Err(PawnIoSetupError::Message(format!(
            "Downloaded PawnIO installer has unexpected size ({size} bytes)"
        )));
    }

    let mut header = [0u8; 4];
    let mut file = fs::File::open(path).map_err(|e| {
        PawnIoSetupError::Message(format!("Failed to open downloaded installer: {e}"))
    })?;
    let read_n = file.read(&mut header).map_err(|e| {
        PawnIoSetupError::Message(format!("Failed to read downloaded installer header: {e}"))
    })?;
    if !validate_pe_header(&header[..read_n]) {
        return Err(PawnIoSetupError::Message(
            "Downloaded PawnIO installer is not a valid Windows executable".to_string(),
        ));
    }

    verify_authenticode_signature(path)
}

fn verify_authenticode_signature(path: &Path) -> Result<(), PawnIoSetupError> {
    let ps = system32_tool(
        r"WindowsPowerShell\v1.0\powershell.exe",
        "powershell.exe",
    );
    let output = Command::new(ps)
        .creation_flags(CREATE_NO_WINDOW)
        .env("AURA_PAWNIO_VERIFY_PATH", path)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            "$sig = Get-AuthenticodeSignature -LiteralPath $env:AURA_PAWNIO_VERIFY_PATH; if ($sig.Status -eq 'Valid') { Write-Output 'Valid'; exit 0 } else { Write-Output $sig.Status; exit 1 }",
        ])
        .output()
        .map_err(|e| {
            PawnIoSetupError::Message(format!(
                "Failed to run Authenticode signature verification: {e}"
            ))
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() && stdout.eq_ignore_ascii_case("Valid") {
        Ok(())
    } else {
        let status_label = if stdout.is_empty() {
            "Unknown".to_string()
        } else {
            stdout
        };
        Err(PawnIoSetupError::Message(format!(
            "PawnIO installer Authenticode signature check failed ({status_label})"
        )))
    }
}

// ---------------------------------------------------------------------------
// Elevated UAC Runner (`ShellExecuteExW` + `WaitForSingleObject`)
// ---------------------------------------------------------------------------

/// Launch an executable with UAC elevation (`runas`), wait up to 5 minutes for completion,
/// and return a clean `PawnIoSetupError::Cancelled` if the user declines the UAC prompt.
pub fn run_elevated_and_wait(exe: &Path, args: &str) -> Result<(), PawnIoSetupError> {
    let wide_exe = to_wide_nul_path(exe);
    let wide_args = (!args.is_empty()).then(|| to_wide_nul_str(args));
    let params_ptr = wide_args
        .as_ref()
        .map(|w| PCWSTR(w.as_ptr()))
        .unwrap_or(PCWSTR::null());

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(wide_exe.as_ptr()),
        lpParameters: params_ptr,
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };

    if let Err(err) = unsafe { ShellExecuteExW(&mut sei) } {
        let last_err = unsafe { GetLastError() };
        if err.code() == ERROR_CANCELLED.to_hresult() || last_err == ERROR_CANCELLED {
            return Err(PawnIoSetupError::Cancelled);
        }
        return Err(PawnIoSetupError::Message(format!(
            "Failed to launch elevated PawnIO process: {err}"
        )));
    }

    if sei.hProcess.is_invalid() || sei.hProcess.0.is_null() {
        return Ok(());
    }
    let proc_handle = OwnedProcessHandle(sei.hProcess);

    let wait_res = unsafe { WaitForSingleObject(proc_handle.0, ELEVATED_WAIT_TIMEOUT_MS) };
    if wait_res == WAIT_TIMEOUT {
        return Err(PawnIoSetupError::Message(
            "Timed out waiting for the PawnIO installer to finish".to_string(),
        ));
    }
    if wait_res != WAIT_OBJECT_0 {
        return Err(PawnIoSetupError::Message(format!(
            "Failed waiting for the PawnIO installer (wait code 0x{:08X})",
            wait_res.0
        )));
    }

    let mut exit_code: u32 = 0;
    if let Err(err) = unsafe { GetExitCodeProcess(proc_handle.0, &mut exit_code) } {
        return Err(PawnIoSetupError::Message(format!(
            "Failed to read PawnIO installer exit code: {err}"
        )));
    }

    if exit_code == 0 {
        Ok(())
    } else if exit_code == ERROR_CANCELLED.0 {
        Err(PawnIoSetupError::Cancelled)
    } else {
        Err(PawnIoSetupError::Message(format!(
            "PawnIO setup exited with code {exit_code}"
        )))
    }
}

// ---------------------------------------------------------------------------
// Signed Modules Auto-Download & Extraction (`tar.exe`)
// ---------------------------------------------------------------------------

fn find_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            find_files_recursive(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

/// Download the latest official signed PawnIO `.bin` modules ZIP, extract it with Windows
/// built-in `tar.exe`, validate binary sizes, and copy `AMDFamily17.bin`, `IntelMSR.bin`,
/// and `LpcIO.bin` into `%APPDATA%\AuraStudio\pawnio\modules\`.
pub fn ensure_signed_modules() -> Result<(), PawnIoSetupError> {
    let temp_guard = TempDirGuard::new(pawnio_temp_root())?;
    let zip_path = temp_guard.path().join("modules.zip");
    let extract_dir = temp_guard.path().join("extracted");
    fs::create_dir_all(&extract_dir).map_err(|e| {
        PawnIoSetupError::Message(format!("Failed to create extract directory: {e}"))
    })?;

    let resolved_url = match fetch_text(PAWNIO_MODULES_API_URL) {
        Ok(json) => extract_zip_url_from_release_json(&json),
        Err(err) => {
            log::warn!(
                "PawnIO.Modules GitHub API lookup failed ({err}); using fallback release URL"
            );
            PAWNIO_MODULES_FALLBACK_URL.to_string()
        }
    };

    if let Err(primary_err) = download_file(&resolved_url, &zip_path) {
        if resolved_url != PAWNIO_MODULES_FALLBACK_URL {
            log::warn!(
                "Primary module download failed ({primary_err}); retrying fallback archive URL"
            );
            download_file(PAWNIO_MODULES_FALLBACK_URL, &zip_path)?;
        } else {
            return Err(primary_err);
        }
    }

    let tar = system32_tool("tar.exe", "tar.exe");
    let tar_out = Command::new(tar)
        .creation_flags(CREATE_NO_WINDOW)
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(&extract_dir)
        .output()
        .map_err(|e| {
            PawnIoSetupError::Message(format!("Failed to invoke Windows tar.exe: {e}"))
        })?;
    if !tar_out.status.success() {
        let stderr = String::from_utf8_lossy(&tar_out.stderr).trim().to_string();
        return Err(PawnIoSetupError::Message(format!(
            "Failed to extract PawnIO modules archive: {stderr}"
        )));
    }

    let dest_dir = target_modules_dir()?;
    fs::create_dir_all(&dest_dir).map_err(|e| {
        PawnIoSetupError::Message(format!(
            "Failed to create module directory {}: {e}",
            dest_dir.display()
        ))
    })?;

    let mut extracted_files = Vec::new();
    find_files_recursive(&extract_dir, &mut extracted_files);

    let mut copied_count = 0usize;
    for &module_name in REQUIRED_MODULE_NAMES {
        let Some(src) = extracted_files.iter().find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(module_name))
        }) else {
            continue;
        };

        let meta = fs::metadata(src).map_err(|e| {
            PawnIoSetupError::Message(format!("Failed to stat extracted {module_name}: {e}"))
        })?;
        let size = meta.len();
        if size < MIN_MODULE_BYTES || size > MAX_MODULE_BYTES {
            return Err(PawnIoSetupError::Message(format!(
                "Extracted {module_name} has invalid size ({size} bytes)"
            )));
        }

        let dst = dest_dir.join(module_name);
        fs::copy(src, &dst).map_err(|e| {
            PawnIoSetupError::Message(format!("Failed to copy {module_name}: {e}"))
        })?;
        copied_count += 1;
    }

    if copied_count == 0 || !has_required_modules() {
        return Err(PawnIoSetupError::Message(
            "Required signed PawnIO modules were not found in the downloaded archive".to_string(),
        ));
    }

    log::info!(
        "Installed {copied_count} signed PawnIO module(s) into {}",
        dest_dir.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Full Orchestrated Auto-Install & 1-Click Uninstall
// ---------------------------------------------------------------------------

/// Automatically download, verify, and install the official PawnIO driver (if missing) and
/// signed `.bin` sensor modules (if missing), invoking `on_stage` on every progress transition.
pub fn auto_install_pawnio(
    mut on_stage: impl FnMut(PawnIoInstallStage),
) -> Result<(), PawnIoSetupError> {
    if !is_driver_installed() {
        let temp_guard = TempDirGuard::new(pawnio_temp_root())?;
        let setup_exe = temp_guard.path().join("PawnIO_setup.exe");

        on_stage(PawnIoInstallStage::DownloadingDriver);
        download_file(PAWNIO_SETUP_URL, &setup_exe)?;
        verify_downloaded_installer(&setup_exe)?;

        on_stage(PawnIoInstallStage::InstallingDriver);
        run_elevated_and_wait(&setup_exe, "-install")?;
        drop(temp_guard);

        // Give Windows a brief moment to finish flushing installed files & starting the service.
        let deadline = Instant::now() + Duration::from_secs(3);
        while !is_driver_installed() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(200));
        }
        if !is_driver_installed() {
            return Err(PawnIoSetupError::Message(
                "PawnIO driver files were not detected after setup completed".to_string(),
            ));
        }
    }

    if !has_required_modules() {
        on_stage(PawnIoInstallStage::DownloadingModules);
        ensure_signed_modules()?;
    }

    Ok(())
}

/// Locate the installed PawnIO uninstaller and invoke it elevated, waiting for completion.
pub fn uninstall_pawnio() -> Result<(), PawnIoSetupError> {
    let mut candidates: Vec<(PathBuf, &'static str)> = vec![
        (PathBuf::from(PAWNIO_DEFAULT_UNINSTALLER), ""),
        (PathBuf::from(PAWNIO_DEFAULT_SETUP), "-uninstall"),
    ];
    if let Some(dll_path) = pawnio::find_dll_path() {
        if let Some(dir) = dll_path.parent() {
            let local_uninst = dir.join("uninstall.exe");
            let local_setup = dir.join("PawnIO_setup.exe");
            if !candidates.iter().any(|(p, _)| p == &local_uninst) {
                candidates.push((local_uninst, ""));
            }
            if !candidates.iter().any(|(p, _)| p == &local_setup) {
                candidates.push((local_setup, "-uninstall"));
            }
        }
    }

    if let Some((exe, args)) = candidates.into_iter().find(|(p, _)| p.is_file()) {
        run_elevated_and_wait(&exe, args)
    } else if !is_driver_installed() {
        Ok(())
    } else {
        Err(PawnIoSetupError::Message(
            "PawnIO uninstaller was not found in C:\\Program Files\\PawnIO\\".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_proxy_server_reg_handles_common_windows_formats() {
        assert_eq!(
            parse_proxy_server_reg("127.0.0.1:7890").as_deref(),
            Some("http://127.0.0.1:7890")
        );
        assert_eq!(
            parse_proxy_server_reg("http=127.0.0.1:7890;https=127.0.0.1:7890").as_deref(),
            Some("http://127.0.0.1:7890")
        );
        assert_eq!(
            parse_proxy_server_reg("http://127.0.0.1:7890").as_deref(),
            Some("http://127.0.0.1:7890")
        );
        assert_eq!(
            parse_proxy_server_reg("http=127.0.0.1:7890;https=127.0.0.1:7897").as_deref(),
            Some("http://127.0.0.1:7897")
        );
        assert_eq!(
            parse_proxy_server_reg("socks=127.0.0.1:1080").as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
        assert_eq!(parse_proxy_server_reg(""), None);
        assert_eq!(parse_proxy_server_reg("   "), None);
    }

    #[test]
    fn extract_zip_url_from_release_json_parses_assets_and_falls_back() {
        let valid_json = r#"{
            "tag_name": "0.2.15",
            "assets": [
                {
                    "name": "checksums.sha256",
                    "browser_download_url": "https://github.com/namazso/PawnIO.Modules/releases/download/0.2.15/checksums.sha256"
                },
                {
                    "name": "release_0_2_15.zip",
                    "browser_download_url": "https://github.com/namazso/PawnIO.Modules/releases/download/0.2.15/release_0_2_15.zip"
                }
            ]
        }"#;
        assert_eq!(
            extract_zip_url_from_release_json(valid_json),
            "https://github.com/namazso/PawnIO.Modules/releases/download/0.2.15/release_0_2_15.zip"
        );

        let no_zip_json = r#"{"assets": [{"browser_download_url": "https://example.com/file.txt"}]}"#;
        assert_eq!(
            extract_zip_url_from_release_json(no_zip_json),
            PAWNIO_MODULES_FALLBACK_URL
        );

        assert_eq!(
            extract_zip_url_from_release_json("{not valid json"),
            PAWNIO_MODULES_FALLBACK_URL
        );
    }

    #[test]
    fn validate_pe_header_accepts_mz_and_rejects_invalid_bytes() {
        assert!(validate_pe_header(b"MZ\x90\x00"));
        assert!(validate_pe_header(b"MZ"));
        assert!(!validate_pe_header(b""));
        assert!(!validate_pe_header(b"M"));
        assert!(!validate_pe_header(b"PK\x03\x04"));
        assert!(!validate_pe_header(b"<!DOCTYPE html>"));
    }

    #[test]
    fn install_stage_busy_logic_matches_expected_states() {
        assert!(!PawnIoInstallStage::default().is_busy());
        assert!(!PawnIoInstallStage::Idle.is_busy());
        assert!(!PawnIoInstallStage::Failed("network error".to_string()).is_busy());
        assert!(PawnIoInstallStage::DownloadingDriver.is_busy());
        assert!(PawnIoInstallStage::InstallingDriver.is_busy());
        assert!(PawnIoInstallStage::DownloadingModules.is_busy());
        assert!(PawnIoInstallStage::Uninstalling.is_busy());
    }
}

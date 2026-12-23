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
use std::process::{Command, Stdio};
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

/// Live transfer progress metrics streamed from `curl.exe --progress-meter`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DownloadProgress {
    /// Completion percentage (`0..=100`) when total size is known.
    pub percent: Option<u8>,
    /// Bytes received so far.
    pub downloaded_bytes: u64,
    /// Total expected bytes when reported by the remote server.
    pub total_bytes: Option<u64>,
    /// Current transfer throughput in bytes per second when available.
    pub speed_bps: Option<u64>,
}

impl DownloadProgress {
    /// Returns completion percentage (`0..=100`), computing it from `downloaded_bytes / total_bytes`
    /// when `percent` is not explicitly populated.
    pub fn effective_percent(&self) -> Option<u8> {
        self.percent.map(|p| p.min(100)).or_else(|| {
            self.total_bytes
                .filter(|&t| t > 0)
                .map(|t| ((self.downloaded_bytes.saturating_mul(100)) / t).min(100) as u8)
        })
    }
}

/// Live progress stage for background PawnIO installation or uninstallation.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum PawnIoInstallStage {
    #[default]
    Idle,
    DownloadingDriver(DownloadProgress),
    InstallingDriver,
    DownloadingModules(DownloadProgress),
    Uninstalling,
    Failed(String),
}

impl PawnIoInstallStage {
    /// Returns `true` while a download, elevated install, module deploy, or uninstall is active.
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::DownloadingDriver(_)
                | Self::InstallingDriver
                | Self::DownloadingModules(_)
                | Self::Uninstalling
        )
    }

    /// Returns live download metrics when a driver or signed-module download is in progress.
    pub fn download_progress(&self) -> Option<&DownloadProgress> {
        match self {
            Self::DownloadingDriver(p) | Self::DownloadingModules(p) => Some(p),
            Self::Idle | Self::InstallingDriver | Self::Uninstalling | Self::Failed(_) => None,
        }
    }

    /// Format a byte count into a concise human-readable unit (`"1.4 MB"`, `"84 KB"`, `"512 B"`).
    pub fn format_bytes_short(bytes: u64) -> String {
        const KIB: f64 = 1024.0;
        const MIB: f64 = 1024.0 * 1024.0;
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

        let b = bytes as f64;
        if b >= 1023.5 * MIB {
            format!("{:.1} GB", b / GIB)
        } else if b >= 1023.5 * KIB {
            format!("{:.1} MB", b / MIB)
        } else if bytes >= 1024 {
            format!("{:.0} KB", b / KIB)
        } else {
            format!("{bytes} B")
        }
    }

    /// Format live transfer telemetry for download stages (e.g. `"48% · 1.6 / 3.3 MB · 1.8 MB/s"`,
    /// `"48% · 1.6 / 3.3 MB"`, or `"420 KB"` when total size is unknown).
    pub fn format_progress_suffix(&self) -> Option<String> {
        let p = self.download_progress()?;
        let mut parts: Vec<String> = Vec::with_capacity(3);

        if let Some(pct) = p.effective_percent() {
            parts.push(format!("{pct}%"));
        }

        if let Some(total) = p.total_bytes.filter(|&t| t > 0) {
            parts.push(format_transfer_ratio(p.downloaded_bytes, total));
        } else if p.downloaded_bytes > 0 {
            parts.push(Self::format_bytes_short(p.downloaded_bytes));
        }

        if let Some(speed) = p.speed_bps.filter(|&s| s > 0) {
            parts.push(format!("{}/s", Self::format_bytes_short(speed)));
        }

        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    }
}

fn format_transfer_ratio(downloaded: u64, total: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    let d = downloaded as f64;
    let t = total as f64;
    if t >= 1023.5 * MIB {
        format!("{:.1} / {:.1} GB", d / GIB, t / GIB)
    } else if t >= 1023.5 * KIB {
        format!("{:.1} / {:.1} MB", d / MIB, t / MIB)
    } else if total >= 1024 {
        format!("{:.0} / {:.0} KB", d / KIB, t / KIB)
    } else {
        format!("{downloaded} / {total} B")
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

/// Parse a `curl.exe` transfer size or speed token (e.g. `"3331k"`, `"450.0k"`, `"1.5M"`,
/// `"83556"`, `"0"`) into bytes using binary 1024-based units (`k`/`K`, `M`, `G`, `T`).
pub fn parse_curl_size(token: &str) -> Option<u64> {
    let s = token.trim();
    if s.is_empty() || s == "--" {
        return None;
    }

    let last = *s.as_bytes().last()?;
    let (num_part, multiplier): (&str, f64) = match last {
        b'k' | b'K' => (&s[..s.len() - 1], 1024.0),
        b'm' | b'M' => (&s[..s.len() - 1], 1024.0 * 1024.0),
        b'g' | b'G' => (&s[..s.len() - 1], 1024.0 * 1024.0 * 1024.0),
        b't' | b'T' => (&s[..s.len() - 1], 1024.0 * 1024.0 * 1024.0 * 1024.0),
        b'0'..=b'9' => (s, 1.0),
        _ => return None,
    };

    if num_part.is_empty() || !num_part.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }

    if multiplier == 1.0 && !num_part.contains('.') {
        return num_part.parse::<u64>().ok();
    }

    let val: f64 = num_part.parse().ok()?;
    if !val.is_finite() || val < 0.0 {
        return None;
    }
    let scaled = (val * multiplier).round();
    if !scaled.is_finite() || scaled < 0.0 || scaled > u64::MAX as f64 {
        return None;
    }
    Some(scaled as u64)
}

fn is_curl_time_token(token: &str) -> bool {
    token == "--:--:--"
        || token.contains(':')
        || (token.len() >= 2
            && matches!(token.as_bytes().last(), Some(b'd' | b'h' | b'm' | b's'))
            && token[..token.len() - 1].bytes().all(|b| b.is_ascii_digit()))
}

/// Parse a single stderr line emitted by `curl.exe --progress-meter`.
///
/// Handles both classic 12-column lines (with `--:--:--` placeholders) and newer curl 8.x lines
/// where unknown time columns are blank (9..=12 tokens). Header, blank, and error lines return `None`.
pub fn parse_curl_progress_line(line: &str) -> Option<DownloadProgress> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if !(9..=12).contains(&tokens.len()) {
        return None;
    }

    let pct_total: u8 = tokens[0].parse().ok()?;
    let total_raw = parse_curl_size(tokens[1])?;
    let pct_recd: u8 = tokens[2].parse().ok()?;
    let downloaded_bytes = parse_curl_size(tokens[3])?;
    let pct_xferd: u8 = tokens[4].parse().ok()?;
    let _xferd = parse_curl_size(tokens[5])?;
    let avg_dload = parse_curl_size(tokens[6])?;
    let _avg_upload = parse_curl_size(tokens[7])?;

    if pct_total > 100 || pct_recd > 100 || pct_xferd > 100 {
        return None;
    }

    for &time_tok in &tokens[8..tokens.len() - 1] {
        if !is_curl_time_token(time_tok) {
            return None;
        }
    }

    let cur_speed = parse_curl_size(tokens[tokens.len() - 1])?;
    let total_bytes = (total_raw > 0).then_some(total_raw);
    let percent = total_bytes.map(|_| pct_recd.max(pct_total).min(100));
    let raw_speed = if cur_speed > 0 { cur_speed } else { avg_dload };
    let speed_bps = (raw_speed > 0).then_some(raw_speed);

    Some(DownloadProgress {
        percent,
        downloaded_bytes,
        total_bytes,
        speed_bps,
    })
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

const PROGRESS_THROTTLE: Duration = Duration::from_millis(100);

fn is_curl_progress_header(trimmed: &str) -> bool {
    (trimmed.starts_with('%') && trimmed.contains("Total") && trimmed.contains("Received"))
        || (trimmed.starts_with("Dload") && trimmed.contains("Upload") && trimmed.contains("Speed"))
}

fn run_curl_hidden(extra_args: &[&str], url: &str) -> Result<Vec<u8>, String> {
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

fn run_curl_download_with_progress(
    extra_args: &[&str],
    url: &str,
    dest: &Path,
    on_progress: &mut impl FnMut(DownloadProgress),
) -> Result<(), String> {
    let curl = system32_tool("curl.exe", "curl.exe");
    let mut cmd = Command::new(curl);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args(extra_args);
    cmd.args([
        "-fL",
        "--progress-meter",
        "--retry",
        "2",
        "--connect-timeout",
        "10",
        "--max-time",
        "90",
    ]);
    cmd.arg("-o").arg(dest);
    cmd.arg(url);
    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch curl.exe: {e}"))?;

    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| "Failed to capture curl.exe progress pipe".to_string())?;

    let mut buf = [0u8; 512];
    let mut pending = Vec::<u8>::with_capacity(256);
    let mut last_emit = Instant::now();
    let mut last_emitted = DownloadProgress::default();
    let mut last_progress = DownloadProgress::default();
    let mut error_lines: Vec<String> = Vec::new();

    let mut handle_line = |raw_line: &str| {
        if let Some(progress) = parse_curl_progress_line(raw_line) {
            last_progress = progress.clone();
            let percent_changed = progress.percent != last_emitted.percent;
            let throttle_elapsed = last_emit.elapsed() >= PROGRESS_THROTTLE;
            if progress != last_emitted && (percent_changed || throttle_elapsed) {
                last_emitted = progress.clone();
                last_emit = Instant::now();
                on_progress(progress);
            }
        } else {
            let trimmed = raw_line.trim();
            if !trimmed.is_empty() && !is_curl_progress_header(trimmed) {
                if error_lines.len() >= 6 {
                    error_lines.remove(0);
                }
                error_lines.push(trimmed.to_string());
            }
        }
    };

    loop {
        match stderr.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                for &b in &buf[..n] {
                    if b == b'\r' || b == b'\n' {
                        if !pending.is_empty() {
                            let line = String::from_utf8_lossy(&pending);
                            handle_line(&line);
                            pending.clear();
                        }
                    } else if pending.len() < 4096 {
                        pending.push(b);
                    }
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    if !pending.is_empty() {
        let line = String::from_utf8_lossy(&pending);
        handle_line(&line);
        pending.clear();
    }

    let status = child
        .wait()
        .map_err(|e| format!("Failed waiting for curl.exe: {e}"))?;

    if status.success() {
        let final_size = fs::metadata(dest).ok().map(|m| m.len());
        let total_bytes = final_size.or(last_progress.total_bytes).or_else(|| {
            (last_progress.downloaded_bytes > 0).then_some(last_progress.downloaded_bytes)
        });
        let downloaded_bytes = final_size
            .or(total_bytes)
            .unwrap_or(last_progress.downloaded_bytes);
        on_progress(DownloadProgress {
            percent: Some(100),
            downloaded_bytes,
            total_bytes,
            speed_bps: last_progress.speed_bps,
        });
        Ok(())
    } else {
        let code = status.code().unwrap_or(-1);
        let detail = error_lines.join(" | ");
        if detail.is_empty() {
            Err(format!("curl.exe exited with status {code}"))
        } else {
            Err(format!("curl.exe failed ({code}): {detail}"))
        }
    }
}

/// Download a file over HTTPS using Windows inbox `curl.exe --progress-meter` (`CREATE_NO_WINDOW`),
/// streaming throttled real-time `DownloadProgress` updates and automatically falling back to the
/// Windows Internet Settings `ProxyServer` registry entry if direct download fails and no proxy
/// environment variable is configured.
pub fn download_file(
    url: &str,
    dest: &Path,
    on_progress: &mut impl FnMut(DownloadProgress),
) -> Result<(), PawnIoSetupError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            PawnIoSetupError::Message(format!("Failed to prepare download folder: {e}"))
        })?;
    }
    let _ = fs::remove_file(dest);
    on_progress(DownloadProgress::default());

    match run_curl_download_with_progress(&[], url, dest, on_progress) {
        Ok(()) => Ok(()),
        Err(first_err) => {
            let _ = fs::remove_file(dest);
            if !has_env_proxy() {
                if let Some(proxy) = read_windows_registry_proxy() {
                    log::info!(
                        "Direct download failed for {url}; retrying via registry proxy {proxy}"
                    );
                    on_progress(DownloadProgress::default());
                    match run_curl_download_with_progress(
                        &["--proxy", &proxy],
                        url,
                        dest,
                        on_progress,
                    ) {
                        Ok(()) => return Ok(()),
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
    match run_curl_hidden(&header_args, url) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes).into_owned()),
        Err(first_err) => {
            if !has_env_proxy() {
                if let Some(proxy) = read_windows_registry_proxy() {
                    let proxy_args = ["-H", "User-Agent: AuraStudio/1.0", "--proxy", &proxy];
                    if let Ok(bytes) = run_curl_hidden(&proxy_args, url) {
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
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if ft.is_dir() {
            find_files_recursive(&path, out);
        } else if ft.is_file() {
            out.push(path);
        }
    }
}

/// Download the latest official signed PawnIO `.bin` modules ZIP, extract it with Windows
/// built-in `tar.exe`, validate binary sizes, and copy `AMDFamily17.bin`, `IntelMSR.bin`,
/// and `LpcIO.bin` into `%APPDATA%\AuraStudio\pawnio\modules\`.
pub fn ensure_signed_modules() -> Result<(), PawnIoSetupError> {
    ensure_signed_modules_with_progress(&mut |_| {})
}

/// Download and deploy signed PawnIO `.bin` modules while streaming live `DownloadProgress` updates.
pub fn ensure_signed_modules_with_progress(
    on_progress: &mut impl FnMut(DownloadProgress),
) -> Result<(), PawnIoSetupError> {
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

    if let Err(primary_err) = download_file(&resolved_url, &zip_path, on_progress) {
        if resolved_url != PAWNIO_MODULES_FALLBACK_URL {
            log::warn!(
                "Primary module download failed ({primary_err}); retrying fallback archive URL"
            );
            download_file(PAWNIO_MODULES_FALLBACK_URL, &zip_path, on_progress)?;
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

        on_stage(PawnIoInstallStage::DownloadingDriver(
            DownloadProgress::default(),
        ));
        download_file(PAWNIO_SETUP_URL, &setup_exe, &mut |progress| {
            on_stage(PawnIoInstallStage::DownloadingDriver(progress));
        })?;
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
        on_stage(PawnIoInstallStage::DownloadingModules(
            DownloadProgress::default(),
        ));
        ensure_signed_modules_with_progress(&mut |progress| {
            on_stage(PawnIoInstallStage::DownloadingModules(progress));
        })?;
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
        run_elevated_and_wait(&exe, args)?;
        // Self-deleting uninstallers may finish removing DLL/EXE slightly after the child exits.
        let deadline = Instant::now() + Duration::from_secs(3);
        while is_driver_installed() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(150));
        }
        Ok(())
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
        assert!(PawnIoInstallStage::DownloadingDriver(DownloadProgress::default()).is_busy());
        assert!(PawnIoInstallStage::InstallingDriver.is_busy());
        assert!(PawnIoInstallStage::DownloadingModules(DownloadProgress::default()).is_busy());
        assert!(PawnIoInstallStage::Uninstalling.is_busy());

        let sample = DownloadProgress {
            percent: Some(48),
            downloaded_bytes: 1_677_722,
            total_bytes: Some(3_460_301),
            speed_bps: Some(1_887_437),
        };
        assert_eq!(
            PawnIoInstallStage::DownloadingDriver(sample.clone()).download_progress(),
            Some(&sample)
        );
        assert_eq!(
            PawnIoInstallStage::DownloadingModules(sample.clone()).download_progress(),
            Some(&sample)
        );
        assert_eq!(PawnIoInstallStage::InstallingDriver.download_progress(), None);
        assert_eq!(PawnIoInstallStage::Idle.download_progress(), None);
    }

    #[test]
    fn parse_curl_size_handles_bytes_k_m_g() {
        assert_eq!(parse_curl_size("3331k"), Some(3331 * 1024));
        assert_eq!(parse_curl_size("450.0k"), Some(450 * 1024));
        assert_eq!(parse_curl_size("128K"), Some(128 * 1024));
        assert_eq!(parse_curl_size("1.5M"), Some(1_572_864));
        assert_eq!(parse_curl_size("2G"), Some(2 * 1024 * 1024 * 1024));
        assert_eq!(parse_curl_size("1T"), Some(1024u64 * 1024 * 1024 * 1024));
        assert_eq!(parse_curl_size("83556"), Some(83_556));
        assert_eq!(parse_curl_size("0"), Some(0));
        assert_eq!(parse_curl_size("--"), None);
        assert_eq!(parse_curl_size(""), None);
        assert_eq!(parse_curl_size("00:02"), None);
        assert_eq!(parse_curl_size("NaN"), None);
    }

    #[test]
    fn parse_curl_progress_line_extracts_percent_bytes_and_speed() {
        // Header, blank, and diagnostic lines must be ignored cleanly.
        assert_eq!(
            parse_curl_progress_line(
                "  % Total    % Received % Xferd  Average Speed   Time    Time     Time  Current"
            ),
            None
        );
        assert_eq!(
            parse_curl_progress_line(
                "                                 Dload  Upload   Total   Spent    Left  Speed"
            ),
            None
        );
        assert_eq!(parse_curl_progress_line("   "), None);
        assert_eq!(
            parse_curl_progress_line("curl: (22) The requested URL returned error: 404"),
            None
        );

        // Classic 12-column curl line with --:--:-- placeholders.
        let classic = parse_curl_progress_line(
            " 48 3331k   48 1600k    0     0  1843k      0  0:00:01  0:00:01 --:--:-- 1843k",
        )
        .expect("classic 12-column progress line should parse");
        assert_eq!(classic.percent, Some(48));
        assert_eq!(classic.total_bytes, Some(3331 * 1024));
        assert_eq!(classic.downloaded_bytes, 1600 * 1024);
        assert_eq!(classic.speed_bps, Some(1843 * 1024));

        // Curl 8.x line where Time Left is blank (11 tokens) and decimal k units are used.
        let curl8_done = parse_curl_progress_line(
            " 99 450.0k  99 445.6k   0      0 178.2k      0   00:02   00:02         178.2k",
        )
        .expect("curl 8.x 11-token progress line should parse");
        assert_eq!(curl8_done.percent, Some(99));
        assert_eq!(curl8_done.total_bytes, Some(450 * 1024));
        assert_eq!(curl8_done.downloaded_bytes, (445.6 * 1024.0_f64).round() as u64);
        assert_eq!(curl8_done.speed_bps, Some((178.2 * 1024.0_f64).round() as u64));

        // Curl 8.x initial 9-token line with all three Time columns blank.
        let curl8_init = parse_curl_progress_line(
            "  0      0   0      0   0      0      0      0                              0",
        )
        .expect("curl 8.x initial line should parse");
        assert_eq!(curl8_init, DownloadProgress::default());

        // Unknown total size (chunked transfer) leaves percent and total_bytes as None.
        let chunked = parse_curl_progress_line(
            "  0     0    0  420k    0     0   512k      0 --:--:--  0:00:01 --:--:--     0",
        )
        .expect("chunked transfer line should parse");
        assert_eq!(chunked.percent, None);
        assert_eq!(chunked.total_bytes, None);
        assert_eq!(chunked.downloaded_bytes, 420 * 1024);
        assert_eq!(chunked.speed_bps, Some(512 * 1024));
    }

    #[test]
    fn format_progress_suffix_formats_mb_and_kb_cleanly() {
        assert_eq!(PawnIoInstallStage::format_bytes_short(512), "512 B");
        assert_eq!(PawnIoInstallStage::format_bytes_short(84 * 1024), "84 KB");
        assert_eq!(
            PawnIoInstallStage::format_bytes_short((1.4 * 1024.0 * 1024.0) as u64),
            "1.4 MB"
        );

        let driver_mid = PawnIoInstallStage::DownloadingDriver(DownloadProgress {
            percent: Some(48),
            downloaded_bytes: (1.6 * 1024.0 * 1024.0) as u64,
            total_bytes: Some((3.3 * 1024.0 * 1024.0) as u64),
            speed_bps: Some((1.8 * 1024.0 * 1024.0) as u64),
        });
        assert_eq!(
            driver_mid.format_progress_suffix().as_deref(),
            Some("48% · 1.6 / 3.3 MB · 1.8 MB/s")
        );

        let driver_zero_speed = PawnIoInstallStage::DownloadingDriver(DownloadProgress {
            percent: Some(48),
            downloaded_bytes: (1.6 * 1024.0 * 1024.0) as u64,
            total_bytes: Some((3.3 * 1024.0 * 1024.0) as u64),
            speed_bps: Some(0),
        });
        assert_eq!(
            driver_zero_speed.format_progress_suffix().as_deref(),
            Some("48% · 1.6 / 3.3 MB")
        );

        let modules_kb = PawnIoInstallStage::DownloadingModules(DownloadProgress {
            percent: Some(50),
            downloaded_bytes: 42 * 1024,
            total_bytes: Some(84 * 1024),
            speed_bps: Some(210 * 1024),
        });
        assert_eq!(
            modules_kb.format_progress_suffix().as_deref(),
            Some("50% · 42 / 84 KB · 210 KB/s")
        );

        let unknown_total = PawnIoInstallStage::DownloadingModules(DownloadProgress {
            percent: None,
            downloaded_bytes: 420 * 1024,
            total_bytes: None,
            speed_bps: None,
        });
        assert_eq!(
            unknown_total.format_progress_suffix().as_deref(),
            Some("420 KB")
        );

        assert_eq!(
            PawnIoInstallStage::DownloadingDriver(DownloadProgress::default())
                .format_progress_suffix(),
            None
        );
        assert_eq!(PawnIoInstallStage::InstallingDriver.format_progress_suffix(), None);
        assert_eq!(PawnIoInstallStage::Idle.format_progress_suffix(), None);
    }
}

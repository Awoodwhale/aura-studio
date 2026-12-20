//! ASUS Aura / Armoury Crate service conflict detector and safe runtime stopper.
//!
//! Uses Windows inbox `sc.exe` with `CREATE_NO_WINDOW` (`0x0800_0000`) so there is:
//! - Zero extra `windows` crate feature bloat in `Cargo.toml`.
//! - Zero console window flashing in the GUI app.
//! - Safe, non-destructive detection and optional stopping of `LightingService`.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Core ASUS Aura Sync service that competes for USB HID access (`0B05:1BED`).
pub const LIGHTING_SERVICE_NAME: &str = "LightingService";
/// Main ASUS Armoury Crate background service.
pub const ARMOURY_SERVICE_NAME: &str = "ArmouryCrateService";
/// Companion ASUS ROG Live service shipped with Armoury Crate.
pub const ROG_LIVE_SERVICE_NAME: &str = "ROG Live Service";

/// Win32 exit codes returned by `sc.exe`.
const WIN32_ERROR_ACCESS_DENIED: i32 = 5;
const WIN32_ERROR_SERVICE_DOES_NOT_EXIST: i32 = 1060;
const WIN32_ERROR_SERVICE_NOT_ACTIVE: i32 = 1062;

/// Snapshot of ASUS background services that can conflict with Aura Studio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AsusConflictStatus {
    /// `true` when `LightingService` is currently `RUNNING` (or starting).
    pub lighting_service_running: bool,
    /// `true` when `ArmouryCrateService` or `ROG Live Service` is currently running.
    pub armoury_running: bool,
}

impl AsusConflictStatus {
    /// Returns `true` if `LightingService` is actively competing for the Aura USB HID controller.
    pub fn has_lighting_conflict(&self) -> bool {
        self.lighting_service_running
    }

    /// Returns `true` if either `LightingService` or Armoury Crate services are running.
    pub fn any_running(&self) -> bool {
        self.lighting_service_running || self.armoury_running
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ServiceState {
    Stopped,
    StartPending,
    StopPending,
    Running,
    NotInstalled,
    Unknown,
}

fn sc_exe_path() -> PathBuf {
    if let Some(root) = std::env::var_os("SystemRoot") {
        let candidate = PathBuf::from(root).join("System32").join("sc.exe");
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from("sc.exe")
}

fn run_sc_hidden(args: &[&str]) -> Result<std::process::Output, String> {
    Command::new(sc_exe_path())
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("无法调用 sc.exe: {e}"))
}

/// Parses `sc.exe query <service>` output across Windows locales.
///
/// `sc.exe` emits Win32 state keywords (`STOPPED`, `START_PENDING`, `STOP_PENDING`,
/// `RUNNING`, `CONTINUE_PENDING`, `PAUSE_PENDING`, `PAUSED`) and numeric state codes
/// (`1`..`7`) after `:` on the `STATE` line even on non-English Windows installations.
fn parse_sc_query_state(stdout: &str) -> ServiceState {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("SERVICE_NAME")
            || trimmed.starts_with("DISPLAY_NAME")
        {
            continue;
        }
        let Some((lhs, rhs)) = trimmed.split_once(':') else {
            continue;
        };
        let lhs_upper = lhs.trim().to_ascii_uppercase();
        let rhs_trimmed = rhs.trim();
        let tokens: Vec<&str> = rhs_trimmed.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }

        // Fast path: match canonical Win32 state names regardless of localized LHS label.
        if tokens.iter().any(|&t| {
            t == "RUNNING" || t == "CONTINUE_PENDING" || t == "PAUSE_PENDING"
        }) {
            return ServiceState::Running;
        }
        if tokens.contains(&"START_PENDING") {
            return ServiceState::StartPending;
        }
        if tokens.contains(&"STOP_PENDING") {
            return ServiceState::StopPending;
        }
        if tokens.contains(&"STOPPED") || tokens.contains(&"PAUSED") {
            return ServiceState::Stopped;
        }

        // Numeric fallback on the `STATE` line (Win32 SERVICE_STATUS dwCurrentState).
        if lhs_upper == "STATE" {
            match tokens[0] {
                "1" | "7" => return ServiceState::Stopped,
                "2" => return ServiceState::StartPending,
                "3" => return ServiceState::StopPending,
                "4" | "5" | "6" => return ServiceState::Running,
                _ => {}
            }
        }
    }
    ServiceState::Unknown
}

fn query_service_state(service_name: &str) -> ServiceState {
    let Ok(output) = run_sc_hidden(&["query", service_name]) else {
        return ServiceState::Unknown;
    };

    if output.status.code() == Some(WIN32_ERROR_SERVICE_DOES_NOT_EXIST) {
        return ServiceState::NotInstalled;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        if stdout.contains("1060") {
            return ServiceState::NotInstalled;
        }
        return ServiceState::Unknown;
    }

    parse_sc_query_state(&stdout)
}

fn is_service_running(service_name: &str) -> bool {
    matches!(
        query_service_state(service_name),
        ServiceState::Running | ServiceState::StartPending
    )
}

/// Checks whether ASUS `LightingService` or Armoury Crate services are currently running.
pub fn check_asus_conflict() -> AsusConflictStatus {
    let lighting_service_running = is_service_running(LIGHTING_SERVICE_NAME);
    let armoury_running =
        is_service_running(ARMOURY_SERVICE_NAME) || is_service_running(ROG_LIVE_SERVICE_NAME);

    AsusConflictStatus {
        lighting_service_running,
        armoury_running,
    }
}

/// Stops ASUS `LightingService` immediately (non-destructively, without changing its startup type)
/// and waits briefly for the service to reach `STOPPED` so the USB HID handle is released.
///
/// Requires Administrator privileges when `LightingService` is currently running.
pub fn stop_lighting_service_now() -> Result<(), String> {
    match query_service_state(LIGHTING_SERVICE_NAME) {
        ServiceState::Stopped | ServiceState::NotInstalled => return Ok(()),
        ServiceState::StopPending => {}
        ServiceState::Running | ServiceState::StartPending | ServiceState::Unknown => {
            let output = run_sc_hidden(&["stop", LIGHTING_SERVICE_NAME])?;
            let code = output.status.code().unwrap_or(-1);
            if !output.status.success() {
                match code {
                    WIN32_ERROR_SERVICE_NOT_ACTIVE | WIN32_ERROR_SERVICE_DOES_NOT_EXIST => {
                        return Ok(());
                    }
                    WIN32_ERROR_ACCESS_DENIED => {
                        return Err(
                            "权限不足：停止 LightingService 需要管理员权限。请以管理员身份运行 Aura Studio，或运行 scripts/switch_from_asus.ps1 -Mode DisableLightingOnly。"
                                .to_string(),
                        );
                    }
                    _ => {
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        let stderr = String::from_utf8_lossy(&output.stderr);
                        let detail = format!("{} {}", stdout.trim(), stderr.trim())
                            .trim()
                            .to_string();
                        if detail.is_empty() {
                            return Err(format!("停止 LightingService 失败 (退出码 {code})"));
                        }
                        return Err(format!(
                            "停止 LightingService 失败 (退出码 {code}): {detail}"
                        ));
                    }
                }
            }
        }
    }

    // Wait up to ~3.75s for SCM to finish stopping LightingService and release the HID handle.
    for _ in 0..25 {
        match query_service_state(LIGHTING_SERVICE_NAME) {
            ServiceState::Stopped | ServiceState::NotInstalled => return Ok(()),
            ServiceState::StartPending
            | ServiceState::StopPending
            | ServiceState::Running
            | ServiceState::Unknown => {
                thread::sleep(Duration::from_millis(150));
            }
        }
    }

    Err("已发送停止指令，但 LightingService 仍在退出中，请稍后重试或重新连接控制器。".to_string())
}

/// Alias for [`stop_lighting_service_now`].
pub fn stop_lighting_service() -> Result<(), String> {
    stop_lighting_service_now()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_running_service_output() {
        let sample = "\r\nSERVICE_NAME: ArmouryCrateService \r\n        TYPE               : 10  WIN32_OWN_PROCESS  \r\n        STATE              : 4  RUNNING \r\n                                (STOPPABLE, NOT_PAUSABLE, ACCEPTS_PRESHUTDOWN)\r\n";
        assert_eq!(parse_sc_query_state(sample), ServiceState::Running);
    }

    #[test]
    fn parses_stopped_service_output() {
        let sample = "\r\nSERVICE_NAME: LightingService \r\n        TYPE               : 10  WIN32_OWN_PROCESS  \r\n        STATE              : 1  STOPPED \r\n";
        assert_eq!(parse_sc_query_state(sample), ServiceState::Stopped);
    }

    #[test]
    fn parses_pending_and_localized_state_lines() {
        let stop_pending = "        ZUSTAND            : 3  STOP_PENDING \n";
        assert_eq!(parse_sc_query_state(stop_pending), ServiceState::StopPending);

        let start_pending = "        STATE              : 2  START_PENDING \n";
        assert_eq!(parse_sc_query_state(start_pending), ServiceState::StartPending);

        let numeric_only = "        STATE              : 4\n";
        assert_eq!(parse_sc_query_state(numeric_only), ServiceState::Running);
    }

    #[test]
    fn ignores_running_in_service_name() {
        let sample = "SERVICE_NAME: RunningDemoService\n        STATE              : 1  STOPPED\n";
        assert_eq!(parse_sc_query_state(sample), ServiceState::Stopped);
    }
}

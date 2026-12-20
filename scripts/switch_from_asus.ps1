<#
.SYNOPSIS
    Safe, 100% reversible ASUS Armoury Crate / Aura Sync auto-start switcher for Aura Studio.

.DESCRIPTION
    Inspects, disables, or restores the ASUS Aura / Armoury Crate Windows services,
    scheduled tasks under \ASUS\, and any ASUS registry Run startup entries on this PC.

    SAFETY GUARANTEE:
    - NEVER deletes files, binaries, registry Run entries, service registrations, or tasks.
    - NEVER uninstalls Armoury Crate, Aura Creator, or any driver/UWP package.
    - Before making any modification, captures the current state into a JSON snapshot at:
        %APPDATA%\AuraStudio\asus_switch_backup.json
    - Restoring with `-Mode RestoreAll` restores exact original startup types (including
      delayed-auto vs auto vs manual) and re-enables all ASUS scheduled tasks and Run entries.

.PARAMETER Mode
    Operation mode (default: Status):
      - Status              : Read-only audit of all ASUS services, \ASUS\ scheduled tasks,
                              startup Run entries, and active ASUS processes (no admin needed).
      - DisableLightingOnly : Stops & disables ONLY Aura lighting conflict services
                              (`LightingService`, `GameSDK Service`). Keeps Armoury Crate,
                              ROG Live Service, and AsusFanControlService intact.
      - DisableAllAsus      : Stops & disables all 11 discovered ASUS/Armoury/AAC services,
                              all scheduled tasks under \ASUS\, and disables any ASUS Run
                              startup entries (via Windows StartupApproved, non-destructive).
                              Note: BIOS Q-Fan continues controlling motherboard fans safely.
      - RestoreAll          : Re-enables and restores all services, \ASUS\ scheduled tasks,
                              and Run startup entries from the JSON backup (or known-good
                              factory defaults if no backup file exists).

.PARAMETER KeepFanControl
    Optional switch for `-Mode DisableAllAsus`. When specified, keeps `AsusFanControlService`
    and its COM helper `asComSvc` enabled while disabling all other ASUS services and tasks.

.PARAMETER BackupPath
    Custom path for the reversible JSON state snapshot.
    Defaults to `%APPDATA%\AuraStudio\asus_switch_backup.json`.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1
    Shows current read-only status (same as `-Mode Status`).

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableLightingOnly
    Run in an elevated (Administrator) shell to disable Aura Sync lighting conflicts only.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode DisableAllAsus
    Run in an elevated (Administrator) shell to cleanly disable all ASUS background services & tasks.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\switch_from_asus.ps1 -Mode RestoreAll
    Run in an elevated (Administrator) shell to restore all ASUS services & tasks to original state.
#>

[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [ValidateSet('Status', 'DisableLightingOnly', 'DisableAllAsus', 'RestoreAll')]
    [string]$Mode = 'Status',

    [switch]$KeepFanControl,

    [string]$BackupPath = (Join-Path (Join-Path $env:APPDATA 'AuraStudio') 'asus_switch_backup.json')
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# ---------------------------------------------------------------------------
# Exact ASUS inventory discovered on this machine (ASUS TUF B850M-PLUS WIFI7)
# ---------------------------------------------------------------------------
# DefaultScStart values correspond to `sc.exe config <name> start= <value>`:
#   auto         = Automatic (Start=2, DelayedAutostart=0)
#   delayed-auto = Automatic (Delayed Start) (Start=2, DelayedAutostart=1)
#   demand       = Manual (Start=3)
#   disabled     = Disabled (Start=4)
$Script:ServiceInventory = @(
    # Tier 1: Aura lighting conflict services (targeted by DisableLightingOnly AND DisableAllAsus)
    @{
        Name           = 'LightingService'
        Tier           = 'Lighting'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'ASUS AURA SYNC lighting service (direct USB HID conflict with Aura Studio)'
    }
    @{
        Name           = 'GameSDK Service'
        Tier           = 'Lighting'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'ASUS Aura GameSDK game-lighting sync daemon'
    }
    # Tier 2: Full Armoury Crate / ASUS suite (additionally targeted by DisableAllAsus)
    @{
        Name           = 'ArmouryCrateService'
        Tier           = 'FullAsus'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'Armoury Crate main service'
    }
    @{
        Name           = 'ROG Live Service'
        Tier           = 'FullAsus'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'ROG Live companion service'
    }
    @{
        Name           = 'SONiXDDRService'
        Tier           = 'FullAsus'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'SONiX AAC DDR light control service (Aac_SnDDR)'
    }
    @{
        Name           = 'AsusFanControlService'
        Tier           = 'FanControl'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'ASUS FanControl service (BIOS Q-Fan remains active when disabled)'
    }
    @{
        Name           = 'asComSvc'
        Tier           = 'FanControl'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'ASUS AXSP COM hardware service (atkexComSvc.exe)'
    }
    @{
        Name           = 'AsusCertService'
        Tier           = 'FullAsus'
        DefaultScStart = 'auto'
        StartOnRestore = $true
        Role           = 'ASUS Certificate Service'
    }
    @{
        Name           = 'AsusUpdateCheck'
        Tier           = 'FullAsus'
        DefaultScStart = 'auto'
        StartOnRestore = $false
        Role           = 'ASUS motherboard update checker'
    }
    @{
        Name           = 'asus'
        Tier           = 'FullAsus'
        DefaultScStart = 'delayed-auto'
        StartOnRestore = $false
        Role           = 'ASUS Update Service (asus, Delayed Auto)'
    }
    @{
        Name           = 'asusm'
        Tier           = 'FullAsus'
        DefaultScStart = 'demand'
        StartOnRestore = $false
        Role           = 'ASUS Update Service (asusm, Manual)'
    }
)

# Exact scheduled tasks discovered under \ASUS\ on this machine.
# Runtime operations also merge any additional tasks present in \ASUS\ dynamically.
$Script:KnownAsusTasks = @(
    @{ TaskPath = '\ASUS\'; TaskName = 'AcPowerNotification';                      DefaultEnabled = $true }
    @{ TaskPath = '\ASUS\'; TaskName = 'ArmourySocketServer';                      DefaultEnabled = $true }
    @{ TaskPath = '\ASUS\'; TaskName = 'ASUSUpdateTaskMachineCore1dcc3744afc1eda'; DefaultEnabled = $true }
    @{ TaskPath = '\ASUS\'; TaskName = 'ASUSUpdateTaskMachineUA';                  DefaultEnabled = $true }
    @{ TaskPath = '\ASUS\'; TaskName = 'NoiseCancelingEngine';                     DefaultEnabled = $true }
    @{ TaskPath = '\ASUS\'; TaskName = 'P508PowerAgent_sdk';                       DefaultEnabled = $true }
)

# Known lingering ASUS/Armoury helper processes spawned by ArmouryCrateService or \ASUS\ tasks
# (only gracefully stopped in DisableAllAsus after services/tasks are disabled).
$Script:AsusHelperProcesses = @(
    'ArmouryCrate.UserSessionHelper'
    'ArmourySwAgent'
    'ArmourySocketServer'
    'ArmouryHtmlDebugServer'
    'asus_framework'
    'AcPowerNotification'
    'NoiseCancelingEngine'
    'P508PowerAgent'
    'TrafficMonitor_ToastService'
    'Aac3572DramHal_x86'
    'AacKingstonDramHal_x64'
    'AacKingstonDramHal_x86'
    'extensionCardHal_x86'
)

$Script:RunKeySpecs = @(
    @{
        Label        = 'HKLM-Run'
        RunPath      = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'
        ApprovedPath = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
    }
    @{
        Label        = 'HKLM-Run32'
        RunPath      = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run'
        ApprovedPath = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32'
    }
    @{
        Label        = 'HKCU-Run'
        RunPath      = 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run'
        ApprovedPath = 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
    }
)

$Script:AsusNamePattern = '(?i)(asus|armoury|aura|lightingservice|roglive|gamesdk|ascomsvc|sonixddr)'

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------
function Test-IsAdministrator {
    $identity  = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Assert-Administrator {
    param([string]$RequestedMode)
    if (-not (Test-IsAdministrator)) {
        Write-Host ""
        Write-Host "[ERROR] Mode '$RequestedMode' requires Administrator privileges." -ForegroundColor Red
        Write-Host "Re-run this script in an elevated PowerShell window, for example:" -ForegroundColor Yellow
        Write-Host "  powershell -NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -Mode $RequestedMode" -ForegroundColor Cyan
        Write-Host ""
        exit 1
    }
}

function Get-ServiceLiveInfo {
    param([string]$Name)

    $cim = Get-CimInstance -ClassName Win32_Service -Filter ("Name='{0}'" -f $Name.Replace("'", "''")) -ErrorAction SilentlyContinue
    if ($null -eq $cim) {
        return [PSCustomObject]@{
            Name        = $Name
            Exists      = $false
            State       = 'NotInstalled'
            StartMode   = 'N/A'
            ScStartType = 'unknown'
            Delayed     = $false
            DisplayName = ''
        }
    }

    $regPath = "HKLM:\SYSTEM\CurrentControlSet\Services\$Name"
    $delayedVal = 0
    try {
        $prop = Get-ItemProperty -Path $regPath -Name DelayedAutostart -ErrorAction SilentlyContinue
        if ($null -ne $prop -and $null -ne $prop.DelayedAutostart) {
            $delayedVal = [int]$prop.DelayedAutostart
        }
    } catch {
        $delayedVal = 0
    }

    $scStart = switch ($cim.StartMode) {
        'Auto'     { if ($delayedVal -eq 1) { 'delayed-auto' } else { 'auto' } }
        'Manual'   { 'demand' }
        'Disabled' { 'disabled' }
        default    { 'demand' }
    }

    return [PSCustomObject]@{
        Name        = $Name
        Exists      = $true
        State       = [string]$cim.State
        StartMode   = [string]$cim.StartMode
        ScStartType = $scStart
        Delayed     = ($delayedVal -eq 1)
        DisplayName = [string]$cim.DisplayName
    }
}

function Get-DiscoveredAsusTasks {
    $map = @{}
    foreach ($known in $Script:KnownAsusTasks) {
        $key = "$($known.TaskPath)$($known.TaskName)"
        $map[$key] = [PSCustomObject]@{
            TaskPath       = $known.TaskPath
            TaskName       = $known.TaskName
            DefaultEnabled = [bool]$known.DefaultEnabled
        }
    }

    $liveTasks = @(Get-ScheduledTask -TaskPath '\ASUS\' -ErrorAction SilentlyContinue)
    foreach ($t in $liveTasks) {
        $key = "$($t.TaskPath)$($t.TaskName)"
        if (-not $map.ContainsKey($key)) {
            $map[$key] = [PSCustomObject]@{
                TaskPath       = [string]$t.TaskPath
                TaskName       = [string]$t.TaskName
                DefaultEnabled = $true
            }
        }
    }

    $results = @()
    foreach ($key in ($map.Keys | Sort-Object)) {
        $entry = $map[$key]
        $task = Get-ScheduledTask -TaskPath $entry.TaskPath -TaskName $entry.TaskName -ErrorAction SilentlyContinue
        if ($null -eq $task) {
            $results += [PSCustomObject]@{
                TaskPath       = $entry.TaskPath
                TaskName       = $entry.TaskName
                Exists         = $false
                State          = 'NotInstalled'
                Enabled        = $false
                DefaultEnabled = $entry.DefaultEnabled
            }
        } else {
            $results += [PSCustomObject]@{
                TaskPath       = [string]$task.TaskPath
                TaskName       = [string]$task.TaskName
                Exists         = $true
                State          = [string]$task.State
                Enabled        = [bool]$task.Settings.Enabled
                DefaultEnabled = $entry.DefaultEnabled
            }
        }
    }
    return $results
}

function Get-DiscoveredAsusRunEntries {
    $entries = @()
    foreach ($spec in $Script:RunKeySpecs) {
        if (-not (Test-Path -Path $spec.RunPath)) {
            continue
        }
        $item = Get-ItemProperty -Path $spec.RunPath -ErrorAction SilentlyContinue
        if ($null -eq $item) {
            continue
        }
        foreach ($p in $item.PSObject.Properties) {
            if ($p.Name -match '^PS(Path|ParentPath|ChildName|Drive|Provider)$') {
                continue
            }
            $valStr = [string]$p.Value
            if ($p.Name -match $Script:AsusNamePattern -or $valStr -match $Script:AsusNamePattern) {
                $approvedBytes = $null
                $isDisabled = $false
                if (Test-Path -Path $spec.ApprovedPath) {
                    $appItem = Get-ItemProperty -Path $spec.ApprovedPath -Name $p.Name -ErrorAction SilentlyContinue
                    if ($null -ne $appItem) {
                        $raw = $appItem.($p.Name)
                        if ($raw -is [byte[]] -and $raw.Length -ge 1) {
                            $approvedBytes = [byte[]]$raw
                            # Windows StartupApproved convention: odd first byte (e.g., 0x03) = Disabled
                            $isDisabled = (($raw[0] -band 1) -eq 1)
                        }
                    }
                }
                $entries += [PSCustomObject]@{
                    Scope         = $spec.Label
                    RunPath       = $spec.RunPath
                    ApprovedPath  = $spec.ApprovedPath
                    Name          = $p.Name
                    Command       = $valStr
                    Disabled      = $isDisabled
                    ApprovedBytes = $approvedBytes
                }
            }
        }
    }
    return $entries
}

function Load-BackupState {
    if (-not (Test-Path -Path $BackupPath)) {
        return $null
    }
    try {
        $raw = Get-Content -Path $BackupPath -Raw -Encoding UTF8
        return ($raw | ConvertFrom-Json)
    } catch {
        Write-Warning "Failed to parse existing backup file '$BackupPath': $_"
        return $null
    }
}

function Save-BaselineBackup {
    param(
        [array]$TargetServices,
        [array]$TargetTasks,
        [array]$TargetRunEntries
    )

    $existing = Load-BackupState
    $svcMap  = @{}
    $taskMap = @{}
    $runMap  = @{}

    if ($null -ne $existing) {
        if ($null -ne $existing.Services) {
            foreach ($s in $existing.Services) {
                $svcMap[[string]$s.Name] = $s
            }
        }
        if ($null -ne $existing.Tasks) {
            foreach ($t in $existing.Tasks) {
                $taskMap["$($t.TaskPath)$($t.TaskName)"] = $t
            }
        }
        if ($null -ne $existing.RunEntries) {
            foreach ($r in $existing.RunEntries) {
                $runMap["$($r.Scope)::$($r.Name)"] = $r
            }
        }
    }

    # Only record items that are NOT already in the baseline backup, so running
    # DisableLightingOnly and later DisableAllAsus preserves the original pre-change state.
    foreach ($svcDef in $TargetServices) {
        $name = [string]$svcDef.Name
        if (-not $svcMap.ContainsKey($name)) {
            $live = Get-ServiceLiveInfo -Name $name
            if ($live.Exists) {
                $svcMap[$name] = [PSCustomObject]@{
                    Name        = $name
                    ScStartType = $live.ScStartType
                    WasRunning  = ($live.State -eq 'Running')
                }
            }
        }
    }

    foreach ($t in $TargetTasks) {
        $key = "$($t.TaskPath)$($t.TaskName)"
        if (-not $taskMap.ContainsKey($key) -and $t.Exists) {
            $taskMap[$key] = [PSCustomObject]@{
                TaskPath   = $t.TaskPath
                TaskName   = $t.TaskName
                WasEnabled = [bool]$t.Enabled
            }
        }
    }

    foreach ($r in $TargetRunEntries) {
        $key = "$($r.Scope)::$($r.Name)"
        if (-not $runMap.ContainsKey($key)) {
            $bytesHex = $null
            if ($null -ne $r.ApprovedBytes) {
                $bytesHex = ($r.ApprovedBytes | ForEach-Object { $_.ToString('X2') }) -join '-'
            }
            $runMap[$key] = [PSCustomObject]@{
                Scope            = $r.Scope
                ApprovedPath     = $r.ApprovedPath
                Name             = $r.Name
                HadApprovedEntry = ($null -ne $r.ApprovedBytes)
                OriginalBytesHex = $bytesHex
            }
        }
    }

    $snapshot = [PSCustomObject]@{
        Version    = 1
        SavedAtUtc = (Get-Date).ToUniversalTime().ToString('o')
        Machine    = $env:COMPUTERNAME
        Services   = @($svcMap.Values | Sort-Object Name)
        Tasks      = @($taskMap.Values | Sort-Object TaskPath, TaskName)
        RunEntries = @($runMap.Values | Sort-Object Scope, Name)
    }

    $dir = Split-Path -Path $BackupPath -Parent
    if (-not [string]::IsNullOrWhiteSpace($dir) -and -not (Test-Path -Path $dir)) {
        New-Item -Path $dir -ItemType Directory -Force | Out-Null
    }

    $json = $snapshot | ConvertTo-Json -Depth 6
    if ($PSCmdlet.ShouldProcess($BackupPath, 'Save reversible ASUS baseline snapshot')) {
        Set-Content -Path $BackupPath -Value $json -Encoding UTF8
        Write-Host "[BACKUP] Baseline saved to: $BackupPath" -ForegroundColor DarkGray
    }
}

function Set-ServiceStartTypeSafe {
    param(
        [string]$Name,
        [string]$ScStartType
    )

    $output = & sc.exe config $Name 'start=' $ScStartType 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw "sc.exe config '$Name' start= $ScStartType failed (exit $LASTEXITCODE): $($output -join ' ')"
    }
}

function Disable-TargetService {
    param([hashtable]$SvcDef)

    $name = $SvcDef.Name
    $live = Get-ServiceLiveInfo -Name $name
    if (-not $live.Exists) {
        Write-Host ("  [SKIP] Service '{0}' is not installed." -f $name) -ForegroundColor DarkGray
        return
    }

    if ($PSCmdlet.ShouldProcess("Service '$name'", 'Stop and set StartupType to Disabled')) {
        # Disable first so SCM/failure-recovery will not auto-restart it while stopping.
        if ($live.ScStartType -ne 'disabled') {
            Set-ServiceStartTypeSafe -Name $name -ScStartType 'disabled'
        }
        if ($live.State -ne 'Stopped') {
            try {
                Stop-Service -Name $name -Force -ErrorAction Stop
            } catch {
                & sc.exe stop $name | Out-Null
            }
            # Wait briefly for clean exit
            for ($i = 0; $i -lt 20; $i++) {
                $check = Get-Service -Name $name -ErrorAction SilentlyContinue
                if ($null -eq $check -or $check.Status -eq 'Stopped') {
                    break
                }
                Start-Sleep -Milliseconds 150
            }
        }
        $after = Get-ServiceLiveInfo -Name $name
        Write-Host ("  [DISABLED] {0,-24} State={1,-8} Start={2}" -f $name, $after.State, $after.ScStartType) -ForegroundColor Green
    }
}

function Restore-TargetService {
    param(
        [hashtable]$SvcDef,
        [hashtable]$BackupServiceMap
    )

    $name = $SvcDef.Name
    $live = Get-ServiceLiveInfo -Name $name
    if (-not $live.Exists) {
        Write-Host ("  [SKIP] Service '{0}' is not installed." -f $name) -ForegroundColor DarkGray
        return
    }

    $targetStart = $SvcDef.DefaultScStart
    $shouldStart = [bool]$SvcDef.StartOnRestore

    if ($BackupServiceMap.ContainsKey($name)) {
        $saved = $BackupServiceMap[$name]
        if (-not [string]::IsNullOrWhiteSpace([string]$saved.ScStartType) -and $saved.ScStartType -ne 'unknown') {
            $targetStart = [string]$saved.ScStartType
        }
        $shouldStart = [bool]$saved.WasRunning
    }

    if ($PSCmdlet.ShouldProcess("Service '$name'", "Restore StartupType='$targetStart' (Start=$shouldStart)")) {
        Set-ServiceStartTypeSafe -Name $name -ScStartType $targetStart
        if ($shouldStart -and $targetStart -ne 'disabled') {
            try {
                Start-Service -Name $name -ErrorAction Stop
            } catch {
                Write-Warning ("Could not start service '{0}' immediately (it will start on next reboot): {1}" -f $name, $_)
            }
        }
        $after = Get-ServiceLiveInfo -Name $name
        Write-Host ("  [RESTORED] {0,-24} State={1,-8} Start={2}" -f $name, $after.State, $after.ScStartType) -ForegroundColor Cyan
    }
}

function Disable-TargetTask {
    param($TaskInfo)

    if (-not $TaskInfo.Exists) {
        return
    }
    $full = "$($TaskInfo.TaskPath)$($TaskInfo.TaskName)"
    if ($PSCmdlet.ShouldProcess("ScheduledTask '$full'", 'Stop and disable')) {
        if ($TaskInfo.State -eq 'Running') {
            Stop-ScheduledTask -TaskPath $TaskInfo.TaskPath -TaskName $TaskInfo.TaskName -ErrorAction SilentlyContinue
        }
        Disable-ScheduledTask -TaskPath $TaskInfo.TaskPath -TaskName $TaskInfo.TaskName | Out-Null
        Write-Host ("  [DISABLED] {0}" -f $full) -ForegroundColor Green
    }
}

function Restore-TargetTask {
    param(
        $TaskInfo,
        [hashtable]$BackupTaskMap
    )

    if (-not $TaskInfo.Exists) {
        return
    }
    $full = "$($TaskInfo.TaskPath)$($TaskInfo.TaskName)"
    $wantEnabled = [bool]$TaskInfo.DefaultEnabled
    if ($BackupTaskMap.ContainsKey($full)) {
        $wantEnabled = [bool]$BackupTaskMap[$full].WasEnabled
    }

    if ($wantEnabled) {
        if ($PSCmdlet.ShouldProcess("ScheduledTask '$full'", 'Enable')) {
            Enable-ScheduledTask -TaskPath $TaskInfo.TaskPath -TaskName $TaskInfo.TaskName | Out-Null
            Write-Host ("  [RESTORED] {0} (Enabled)" -f $full) -ForegroundColor Cyan
        }
    } else {
        Write-Host ("  [KEPT]     {0} (was originally disabled)" -f $full) -ForegroundColor DarkGray
    }
}

function Disable-TargetRunEntry {
    param($Entry)

    $label = "$($Entry.Scope)::$($Entry.Name)"
    if ($PSCmdlet.ShouldProcess("StartupApproved '$label'", 'Disable via StartupApproved (non-destructive)')) {
        if (-not (Test-Path -Path $Entry.ApprovedPath)) {
            New-Item -Path $Entry.ApprovedPath -Force | Out-Null
        }
        # Standard Windows Task Manager disabled StartupApproved marker (12 bytes, byte 0 = 0x03)
        [byte[]]$disabledMarker = @(3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        New-ItemProperty -Path $Entry.ApprovedPath -Name $Entry.Name -PropertyType Binary -Value $disabledMarker -Force | Out-Null
        Write-Host ("  [DISABLED] Run entry {0}" -f $label) -ForegroundColor Green
    }
}

function Restore-TargetRunEntries {
    param(
        [array]$CurrentEntries,
        $BackupState
    )

    $handled = @{}

    if ($null -ne $BackupState -and $null -ne $BackupState.RunEntries) {
        foreach ($saved in $BackupState.RunEntries) {
            $key = "$($saved.Scope)::$($saved.Name)"
            $handled[$key] = $true
            if ($PSCmdlet.ShouldProcess("StartupApproved '$key'", 'Restore original approval state')) {
                if ($saved.HadApprovedEntry -and -not [string]::IsNullOrWhiteSpace([string]$saved.OriginalBytesHex)) {
                    [byte[]]$origBytes = ($saved.OriginalBytesHex -split '-') | ForEach-Object { [Convert]::ToByte($_, 16) }
                    if (-not (Test-Path -Path $saved.ApprovedPath)) {
                        New-Item -Path $saved.ApprovedPath -Force | Out-Null
                    }
                    New-ItemProperty -Path $saved.ApprovedPath -Name $saved.Name -PropertyType Binary -Value $origBytes -Force | Out-Null
                } else {
                    if (Test-Path -Path $saved.ApprovedPath) {
                        Remove-ItemProperty -Path $saved.ApprovedPath -Name $saved.Name -ErrorAction SilentlyContinue
                    }
                }
                Write-Host ("  [RESTORED] Run entry {0}" -f $key) -ForegroundColor Cyan
            }
        }
    }

    foreach ($entry in $CurrentEntries) {
        $key = "$($entry.Scope)::$($entry.Name)"
        if (-not $handled.ContainsKey($key) -and $entry.Disabled) {
            if ($PSCmdlet.ShouldProcess("StartupApproved '$key'", 'Enable')) {
                [byte[]]$enabledMarker = @(2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
                New-ItemProperty -Path $entry.ApprovedPath -Name $entry.Name -PropertyType Binary -Value $enabledMarker -Force | Out-Null
                Write-Host ("  [RESTORED] Run entry {0}" -f $key) -ForegroundColor Cyan
            }
        }
    }
}

function Show-StatusReport {
    Write-Host ""
    Write-Host "========================================================================" -ForegroundColor Cyan
    Write-Host "  Aura Studio - ASUS Conflict & Auto-Start Status (Read-Only Audit)" -ForegroundColor Cyan
    Write-Host "========================================================================" -ForegroundColor Cyan

    Write-Host ""
    Write-Host "[1] ASUS / Aura / Armoury Crate Windows Services:" -ForegroundColor Yellow
    $svcRows = foreach ($def in $Script:ServiceInventory) {
        $live = Get-ServiceLiveInfo -Name $def.Name
        [PSCustomObject]@{
            Tier       = $def.Tier
            Service    = $def.Name
            State      = $live.State
            StartType  = $live.ScStartType
            Role       = $def.Role
        }
    }
    $svcRows | Format-Table -AutoSize

    Write-Host "[2] ASUS Scheduled Tasks (\ASUS\):" -ForegroundColor Yellow
    $tasks = @(Get-DiscoveredAsusTasks)
    if ($tasks.Count -eq 0) {
        Write-Host "  (None found)" -ForegroundColor DarkGray
    } else {
        $tasks | Select-Object TaskPath, TaskName, State, Enabled | Format-Table -AutoSize
    }

    Write-Host "[3] ASUS Registry Run Startup Entries (HKLM / HKLM-WOW6432 / HKCU):" -ForegroundColor Yellow
    $runEntries = @(Get-DiscoveredAsusRunEntries)
    if ($runEntries.Count -eq 0) {
        Write-Host "  (None found - ASUS starts via Windows Services and \ASUS\ Scheduled Tasks on this machine)" -ForegroundColor DarkGray
    } else {
        $runEntries | Select-Object Scope, Name, Disabled, Command | Format-Table -AutoSize
    }

    Write-Host ""
    Write-Host "[4] Active ASUS / Armoury Helper Processes:" -ForegroundColor Yellow
    $runningHelpers = @(Get-Process -ErrorAction SilentlyContinue | Where-Object {
        $Script:AsusHelperProcesses -contains $_.Name -or $_.Name -match '^(LightingService|ArmouryCrate|ROGLiveService|GameSDK|SONiXDDRService|AsusFanControlService|AsusCertService|atkexComSvc)'
    } | Sort-Object Name)
    if ($runningHelpers.Count -eq 0) {
        Write-Host "  (None running)" -ForegroundColor Green
    } else {
        $grouped = $runningHelpers | Group-Object Name | ForEach-Object {
            [PSCustomObject]@{
                Process = $_.Name
                Count   = $_.Count
                PIDs    = ($_.Group.Id -join ', ')
            }
        }
        $grouped | Format-Table -AutoSize
    }

    Write-Host "[5] Reversible Backup Snapshot:" -ForegroundColor Yellow
    if (Test-Path -Path $BackupPath) {
        $bak = Load-BackupState
        if ($null -ne $bak) {
            Write-Host ("  Present: {0} (saved {1})" -f $BackupPath, $bak.SavedAtUtc) -ForegroundColor Green
        } else {
            Write-Host ("  Present (unreadable): {0}" -f $BackupPath) -ForegroundColor Yellow
        }
    } else {
        Write-Host ("  Not created yet ({0})" -f $BackupPath) -ForegroundColor DarkGray
    }

    $lightingLive = Get-ServiceLiveInfo -Name 'LightingService'
    Write-Host ""
    if ($lightingLive.State -eq 'Running') {
        Write-Host "[CONFLICT] LightingService is RUNNING and will fight Aura Studio for USB HID 0B05:1BED." -ForegroundColor Red
        Write-Host "           Run elevated with `-Mode DisableLightingOnly` or `-Mode DisableAllAsus`." -ForegroundColor Yellow
    } elseif ($lightingLive.ScStartType -eq 'auto' -or $lightingLive.ScStartType -eq 'delayed-auto') {
        Write-Host "[ADVISORY] LightingService is Stopped right now, but StartType is '$($lightingLive.ScStartType)' (will auto-start after reboot)." -ForegroundColor Yellow
        Write-Host "           Run elevated with `-Mode DisableLightingOnly` or `-Mode DisableAllAsus` to prevent reboot conflicts." -ForegroundColor Yellow
    } else {
        Write-Host "[OK] LightingService is stopped and disabled. Safe for Aura Studio!" -ForegroundColor Green
    }
    Write-Host ""
}

# ---------------------------------------------------------------------------
# Main Dispatch
# ---------------------------------------------------------------------------
switch ($Mode) {
    'Status' {
        Show-StatusReport
    }

    'DisableLightingOnly' {
        Assert-Administrator -RequestedMode $Mode
        Write-Host ""
        Write-Host "=== Disabling ASUS Aura Lighting Conflict Services Only ===" -ForegroundColor Cyan
        $targets = @($Script:ServiceInventory | Where-Object { $_.Tier -eq 'Lighting' })
        Save-BaselineBackup -TargetServices $targets -TargetTasks @() -TargetRunEntries @()
        foreach ($svc in $targets) {
            Disable-TargetService -SvcDef $svc
        }
        Write-Host ""
        Write-Host "Done! Armoury Crate & AsusFanControlService were left untouched." -ForegroundColor Green
        Write-Host "To undo at any time, run: .\scripts\switch_from_asus.ps1 -Mode RestoreAll" -ForegroundColor DarkGray
        Write-Host ""
    }

    'DisableAllAsus' {
        Assert-Administrator -RequestedMode $Mode
        Write-Host ""
        Write-Host "=== Disabling All ASUS Armoury Crate / Aura Services, Tasks & Run Entries ===" -ForegroundColor Cyan

        $targets = @($Script:ServiceInventory | Where-Object {
            if ($KeepFanControl -and $_.Tier -eq 'FanControl') { $false } else { $true }
        })
        $tasks      = @(Get-DiscoveredAsusTasks)
        $runEntries = @(Get-DiscoveredAsusRunEntries)

        Save-BaselineBackup -TargetServices $targets -TargetTasks $tasks -TargetRunEntries $runEntries

        Write-Host ""
        Write-Host "Disabling services..." -ForegroundColor Yellow
        if ($KeepFanControl) {
            Write-Host "  (-KeepFanControl set: keeping AsusFanControlService and asComSvc enabled)" -ForegroundColor DarkGray
        } else {
            Write-Host "  (Note: BIOS Q-Fan continues controlling motherboard fans safely without AsusFanControlService)" -ForegroundColor DarkGray
        }
        foreach ($svc in $targets) {
            Disable-TargetService -SvcDef $svc
        }

        Write-Host ""
        Write-Host "Disabling \ASUS\ scheduled tasks..." -ForegroundColor Yellow
        foreach ($t in $tasks) {
            Disable-TargetTask -TaskInfo $t
        }

        if ($runEntries.Count -gt 0) {
            Write-Host ""
            Write-Host "Disabling ASUS registry Run entries (via StartupApproved)..." -ForegroundColor Yellow
            foreach ($r in $runEntries) {
                Disable-TargetRunEntry -Entry $r
            }
        }

        Write-Host ""
        Write-Host "Stopping lingering ASUS helper processes..." -ForegroundColor Yellow
        foreach ($procName in $Script:AsusHelperProcesses) {
            $procs = @(Get-Process -Name $procName -ErrorAction SilentlyContinue)
            if ($procs.Count -gt 0) {
                if ($PSCmdlet.ShouldProcess("Process '$procName' ($($procs.Count) instance(s))", 'Stop process')) {
                    $procs | Stop-Process -Force -ErrorAction SilentlyContinue
                    Write-Host ("  [STOPPED]  {0} ({1} process(es))" -f $procName, $procs.Count) -ForegroundColor Green
                }
            }
        }

        Write-Host ""
        Write-Host "Done! All ASUS auto-start items have been safely disabled (nothing uninstalled/deleted)." -ForegroundColor Green
        Write-Host "To restore everything to original state, run: .\scripts\switch_from_asus.ps1 -Mode RestoreAll" -ForegroundColor DarkGray
        Write-Host ""
    }

    'RestoreAll' {
        Assert-Administrator -RequestedMode $Mode
        Write-Host ""
        Write-Host "=== Restoring All ASUS Services, Scheduled Tasks & Startup Entries ===" -ForegroundColor Cyan

        $backup = Load-BackupState
        $backupSvcMap  = @{}
        $backupTaskMap = @{}
        if ($null -ne $backup) {
            Write-Host ("Using saved baseline snapshot: {0}" -f $BackupPath) -ForegroundColor DarkGray
            if ($null -ne $backup.Services) {
                foreach ($s in $backup.Services) { $backupSvcMap[[string]$s.Name] = $s }
            }
            if ($null -ne $backup.Tasks) {
                foreach ($t in $backup.Tasks) { $backupTaskMap["$($t.TaskPath)$($t.TaskName)"] = $t }
            }
        } else {
            Write-Host "No backup snapshot found; restoring known-good factory defaults for this machine." -ForegroundColor Yellow
        }

        Write-Host ""
        Write-Host "Restoring services..." -ForegroundColor Yellow
        foreach ($svc in $Script:ServiceInventory) {
            Restore-TargetService -SvcDef $svc -BackupServiceMap $backupSvcMap
        }

        Write-Host ""
        Write-Host "Restoring \ASUS\ scheduled tasks..." -ForegroundColor Yellow
        $tasks = @(Get-DiscoveredAsusTasks)
        foreach ($t in $tasks) {
            Restore-TargetTask -TaskInfo $t -BackupTaskMap $backupTaskMap
        }

        $runEntries = @(Get-DiscoveredAsusRunEntries)
        if ($runEntries.Count -gt 0 -or ($null -ne $backup -and $null -ne $backup.RunEntries -and @($backup.RunEntries).Count -gt 0)) {
            Write-Host ""
            Write-Host "Restoring ASUS registry Run startup entries..." -ForegroundColor Yellow
            Restore-TargetRunEntries -CurrentEntries $runEntries -BackupState $backup
        }

        Write-Host ""
        Write-Host "Done! All ASUS services and scheduled tasks have been restored." -ForegroundColor Green
        Write-Host ""
    }
}

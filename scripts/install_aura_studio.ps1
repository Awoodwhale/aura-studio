param(
    [switch]$CreateStartMenuShortcut = $true,
    [switch]$Launch
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$srcExe = Join-Path $repoRoot "target\release\aura-studio.exe"
if (-not (Test-Path $srcExe)) {
    $bundledExe = Join-Path $repoRoot "aura-studio.exe"
    if (Test-Path $bundledExe) {
        $srcExe = $bundledExe
    } else {
        throw "Release binary not found: $srcExe (or $bundledExe). Please run 'cargo build --release' first."
    }
}

$installDir = Join-Path $env:LOCALAPPDATA "Programs\AuraStudio"
$destExe = Join-Path $installDir "aura-studio.exe"

# Stop existing Aura Studio instance if running so we can replace the binary cleanly
Get-Process -Name "aura-studio" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 350

New-Item -ItemType Directory -Path $installDir -Force | Out-Null
# Copy-Item creates a new file inheriting %LOCALAPPDATA%\Programs ACLs (normal integrity level)
Copy-Item -Path $srcExe -Destination $destExe -Force

Write-Output "INSTALLED_EXE=$destExe"

if ($CreateStartMenuShortcut) {
    $startMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
    $lnkPath = Join-Path $startMenuDir "Aura Studio.lnk"
    $wsh = New-Object -ComObject WScript.Shell
    $sc = $wsh.CreateShortcut($lnkPath)
    $sc.TargetPath = $destExe
    $sc.WorkingDirectory = $installDir
    $sc.IconLocation = "$destExe,0"
    $sc.Description = "Aura Studio — Zero-Bloat Native Windows ARGB Lighting Console"
    $sc.Save()
    Write-Output "START_MENU_SHORTCUT=$lnkPath"
}

if ($Launch) {
    $res = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = "`"$destExe`"" }
    if ($res.ReturnValue -ne 0) {
        throw "Failed to launch installed aura-studio.exe (ReturnValue=$($res.ReturnValue))"
    }
    Write-Output "LAUNCHED_PID=$($res.ProcessId)"
}

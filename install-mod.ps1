# Build the SkinsRestorer native export and attach it to an existing Horizon server.
# This script does NOT create a server and does NOT install game files.
[CmdletBinding()]
param(
    [string]$ServerDir,
    [string]$ModDir = $PSScriptRoot,
    [string]$Version = $(if ($env:HORIZON_VERSION) { $env:HORIZON_VERSION } else { "nightly-2026-12-20-c666da0" }),
    [string]$ExportDir,
    [string]$Launcher = $env:HORIZON_LAUNCHER,
    [string]$HorizonServer = $env:HORIZON_SERVER,
    [switch]$Rebuild,
    [switch]$Restart,
    [switch]$NoConfig,
    [switch]$Help
)

$ErrorActionPreference = "Stop"

if ($Help) {
    @"
Usage: .\install-mod.ps1 [options]

Builds the SkinsRestorer standalone server export with horizon-launcher and
points an existing Horizon server's engine.path at the exported engine.

Options:
  -ServerDir DIR     Existing server folder containing server.toml
                     (default: current folder if it has server.toml, else ~\jomokers)
  -ModDir DIR        Mod source folder (default: folder containing this script)
  -Version TAG       Horizon version/tag to build against
                     (default: nightly-2026-12-20-c666da0 or `$env:HORIZON_VERSION)
  -ExportDir DIR     Export folder
                     (default: ~\skinsrestorer-export-<short-commit>)
  -Launcher PATH     horizon-launcher.exe (default: auto-detect on PATH)
  -HorizonServer PATH horizon-server.exe (default: auto-detect on PATH or %LOCALAPPDATA%\Horizon)
  -Rebuild           Build again even if the exported engine already exists
  -Restart           Restart the server after updating engine.path
  -NoConfig          Only build the export; do not edit server config
  -Help              Show this help

Examples:
  .\install-mod.ps1 -ServerDir C:\servers\jomokers -Restart
  .\install-mod.ps1 -ServerDir C:\servers\jomokers -Rebuild -Restart
"@ | Write-Host
    exit 0
}

function Fail([string]$Message) {
    Write-Error $Message
    exit 1
}

function Resolve-Executable {
    param([string]$Name, [string[]]$Candidates)
    $cmd = Get-Command $Name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($candidate in $Candidates) {
        if ($candidate -and (Test-Path -LiteralPath $candidate)) { return $candidate }
    }
    return $null
}

$ModDir = (Resolve-Path -LiteralPath $ModDir).Path
if (-not (Test-Path -LiteralPath (Join-Path $ModDir "horizon-mod.toml")) -or
    -not (Test-Path -LiteralPath (Join-Path $ModDir "Cargo.toml"))) {
    Fail "$ModDir does not look like the SkinsRestorer mod source folder"
}
if (-not (Test-Path -LiteralPath (Join-Path $ModDir "Cargo.lock"))) {
    Write-Warning "Cargo.lock is missing; native-lock will recreate it"
}

if (-not $Launcher) {
    $Launcher = Resolve-Executable "horizon-launcher.exe" @(
        (Join-Path $env:LOCALAPPDATA "Horizon\horizon-launcher.exe")
    )
    if (-not $Launcher) { $Launcher = Resolve-Executable "horizon-launcher" @() }
}
if (-not $Launcher) {
    Fail "horizon-launcher not found; install it from https://playhorizon.dev/download and put it on PATH, or pass -Launcher PATH"
}

if (-not $ExportDir) {
    $short = ($Version -split '-')[-1]
    $ExportDir = Join-Path $HOME "skinsrestorer-export-$short"
}
$ExportDir = [System.IO.Path]::GetFullPath($ExportDir)
$Engine = Join-Path $ExportDir "horizon-engine.exe"

if (-not $NoConfig) {
    if (-not $ServerDir) {
        if (Test-Path -LiteralPath (Join-Path (Get-Location) "server.toml")) {
            $ServerDir = (Get-Location).Path
        } elseif (Test-Path -LiteralPath (Join-Path $HOME "jomokers\server.toml")) {
            $ServerDir = Join-Path $HOME "jomokers"
        }
    }
    if (-not $ServerDir) {
        Fail "server folder not found; pass -ServerDir DIR (must contain server.toml)"
    }
    $ServerDir = (Resolve-Path -LiteralPath $ServerDir).Path
    if (-not (Test-Path -LiteralPath (Join-Path $ServerDir "server.toml"))) {
        Fail "$ServerDir\server.toml not found"
    }

    if (-not $HorizonServer) {
        $HorizonServer = Resolve-Executable "horizon-server.exe" @(
            (Join-Path $env:LOCALAPPDATA "Horizon\horizon-server.exe")
        )
        if (-not $HorizonServer) { $HorizonServer = Resolve-Executable "horizon-server" @() }
    }
    if (-not $HorizonServer) {
        Fail "horizon-server not found; install it or add it to PATH"
    }
}

if (-not (Test-Path -LiteralPath $Engine) -or $Rebuild) {
    Write-Host "==> Building SkinsRestorer export ($Version)"
    Write-Host "    mod:    $ModDir"
    Write-Host "    export: $ExportDir"
    $parent = Split-Path -Parent $ExportDir
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }

    & $Launcher native-lock $ModDir
    if ($LASTEXITCODE -ne 0) { Fail "horizon-launcher native-lock failed (exit $LASTEXITCODE)" }

    & $Launcher native-build $ModDir `
        --server-output $ExportDir `
        --version $Version `
        --trust-native-code
    if ($LASTEXITCODE -ne 0) { Fail "horizon-launcher native-build failed (exit $LASTEXITCODE)" }
} else {
    Write-Host "==> Using existing export: $Engine (pass -Rebuild to rebuild)"
}

if (-not (Test-Path -LiteralPath $Engine)) {
    Fail "export did not produce $Engine"
}

if ($NoConfig) {
    Write-Host "==> Export ready: $Engine"
    Write-Host "    Set engine.path in your server config to this file."
    exit 0
}

Write-Host "==> Updating server config: $ServerDir"
& $HorizonServer --dir $ServerDir config set "engine.path=$Engine"
if ($LASTEXITCODE -ne 0) { Fail "horizon-server config set failed (exit $LASTEXITCODE)" }

if ($Restart) {
    Write-Host "==> Restarting server"
    & $HorizonServer --dir $ServerDir restart
    if ($LASTEXITCODE -ne 0) { Fail "horizon-server restart failed (exit $LASTEXITCODE)" }
} else {
    Write-Host "==> Done. Restart the server to load the mod:"
    Write-Host "    horizon-server --dir `"$ServerDir`" restart"
}

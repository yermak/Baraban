#Requires -Version 5.1
<#
.SYNOPSIS
    Builds Baraban — Go backend + React/TypeScript frontend + Electron installer.
.DESCRIPTION
    Checks for Go and Node.js, installs them via winget if missing, then
    produces a Windows installer in the release\ directory.
.EXAMPLE
    .\build.ps1
#>

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# ── Minimum required versions ──────────────────────────────────────────────────
$MIN_GO_MAJOR   = 1
$MIN_GO_MINOR   = 26
$MIN_NODE_MAJOR = 24

# ── Helpers ────────────────────────────────────────────────────────────────────
function Write-Step  ([string]$msg) { Write-Host "`n==> $msg" -ForegroundColor Cyan }
function Write-Ok    ([string]$msg) { Write-Host "    [OK] $msg"   -ForegroundColor Green }
function Write-Warn  ([string]$msg) { Write-Host "    [!!] $msg"   -ForegroundColor Yellow }
function Write-Fatal ([string]$msg) {
    Write-Host "`n[FAIL] $msg" -ForegroundColor Red
    exit 1
}

function Refresh-Path {
    $machine = [System.Environment]::GetEnvironmentVariable('PATH', 'Machine')
    $user    = [System.Environment]::GetEnvironmentVariable('PATH', 'User')
    $env:PATH = "$machine;$user"
}

function Assert-Winget {
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        Write-Fatal @"
winget (Windows Package Manager) was not found.
Install it from the Microsoft Store: App Installer
or visit https://aka.ms/getwinget
Then re-run this script.
"@
    }
}

# Returns $true if $candidate version >= $major.$minor
function Is-VersionAtLeast ([string]$candidate, [int]$major, [int]$minor) {
    if ($candidate -match '(\d+)\.(\d+)') {
        $cMajor = [int]$Matches[1]
        $cMinor = [int]$Matches[2]
        return ($cMajor -gt $major) -or ($cMajor -eq $major -and $cMinor -ge $minor)
    }
    return $false
}

# ── Prerequisite checks & installs ────────────────────────────────────────────
function Ensure-Go {
    Write-Step "Checking Go"

    $goCmd = Get-Command go -ErrorAction SilentlyContinue
    if ($goCmd) {
        $raw = & go version 2>&1   # e.g. "go version go1.23.4 windows/amd64"
        if ($raw -match 'go(\d+\.\d+)') {
            $ver = $Matches[1]
            if (Is-VersionAtLeast $ver $MIN_GO_MAJOR $MIN_GO_MINOR) {
                Write-Ok "Go $ver found — meets minimum $MIN_GO_MAJOR.$MIN_GO_MINOR"
                return
            }
            Write-Warn "Go $ver found but $MIN_GO_MAJOR.$MIN_GO_MINOR+ is required — upgrading"
        }
    } else {
        Write-Warn "Go not found — installing"
    }

    Assert-Winget
    Write-Host "    Installing Go via winget..." -ForegroundColor DarkCyan
    winget install --id GoLang.Go --exact --accept-source-agreements --accept-package-agreements --silent
    if ($LASTEXITCODE -ne 0) { Write-Fatal "winget failed to install Go (exit $LASTEXITCODE)" }

    Refresh-Path

    if (-not (Get-Command go -ErrorAction SilentlyContinue)) {
        Write-Fatal "Go was installed but 'go' is still not in PATH. Open a new terminal and re-run."
    }
    Write-Ok "Go installed successfully"
}

function Ensure-Node {
    Write-Step "Checking Node.js / npm"

    $nodeCmd = Get-Command node -ErrorAction SilentlyContinue
    if ($nodeCmd) {
        $raw = & node --version 2>&1   # e.g. "v20.11.0"
        if ($raw -match 'v(\d+)\.(\d+)') {
            $nodeMajor = [int]$Matches[1]
            if ($nodeMajor -ge $MIN_NODE_MAJOR) {
                $npmVer = & npm --version 2>&1
                Write-Ok "Node.js $raw  /  npm $npmVer — meets minimum v$MIN_NODE_MAJOR"
                return
            }
            Write-Warn "Node.js $raw found but v$MIN_NODE_MAJOR+ is required — upgrading"
        }
    } else {
        Write-Warn "Node.js not found — installing"
    }

    Assert-Winget
    Write-Host "    Installing Node.js LTS via winget..." -ForegroundColor DarkCyan
    winget install --id OpenJS.NodeJS.LTS --exact --accept-source-agreements --accept-package-agreements --silent
    if ($LASTEXITCODE -ne 0) { Write-Fatal "winget failed to install Node.js (exit $LASTEXITCODE)" }

    Refresh-Path

    if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
        Write-Fatal "Node.js was installed but 'node' is still not in PATH. Open a new terminal and re-run."
    }
    Write-Ok "Node.js installed successfully"
}

# ── Postgres binaries (zonky.io / fergusstrange embedded-postgres) ─────────────
$PG_VERSION = '16.6.0'

function Ensure-PostgresBinaries {
    Write-Step "Checking embedded Postgres binaries  (pgbin\)"

    $pgBinDir = Join-Path $PSScriptRoot 'pgbin'
    $initdb   = Join-Path $pgBinDir 'bin\initdb.exe'

    if (Test-Path $initdb) {
        Write-Ok "pgbin already populated  ($PG_VERSION)"
        return
    }

    if (Test-Path $pgBinDir) { Remove-Item $pgBinDir -Recurse -Force }
    New-Item -ItemType Directory -Path $pgBinDir | Out-Null

    $tmpRoot = Join-Path $env:TEMP "baraban-pgbin-$([guid]::NewGuid())"
    New-Item -ItemType Directory -Path $tmpRoot | Out-Null

    try {
        $jarUrl  = "https://repo1.maven.org/maven2/io/zonky/test/postgres/embedded-postgres-binaries-windows-amd64/$PG_VERSION/embedded-postgres-binaries-windows-amd64-$PG_VERSION.jar"
        $jarPath = Join-Path $tmpRoot 'pg.jar'
        Write-Host "    Downloading $jarUrl" -ForegroundColor DarkCyan
        Invoke-WebRequest -Uri $jarUrl -OutFile $jarPath -UseBasicParsing
        if (-not (Test-Path $jarPath)) { Write-Fatal "download failed: $jarUrl" }

        # The jar is a zip; rename to .zip so Expand-Archive accepts it, then extract
        $zipPath    = Join-Path $tmpRoot 'pg.zip'
        Rename-Item -Path $jarPath -NewName 'pg.zip'
        $jarExtract = Join-Path $tmpRoot 'jar'
        Expand-Archive -Path $zipPath -DestinationPath $jarExtract -Force
        $txz = Get-ChildItem -Path $jarExtract -Filter '*.txz' -Recurse | Select-Object -First 1
        if (-not $txz) { Write-Fatal "no .txz found in $jarPath" }

        Write-Host "    Extracting $($txz.Name) -> pgbin\" -ForegroundColor DarkCyan
        & tar.exe -xf $txz.FullName -C $pgBinDir
        if ($LASTEXITCODE -ne 0) { Write-Fatal "tar.exe failed (exit $LASTEXITCODE) extracting $($txz.FullName)" }

        if (-not (Test-Path $initdb)) {
            Write-Fatal "initdb.exe not found at $initdb after extraction"
        }

        Write-Ok "pgbin populated  ($PG_VERSION)"
    } finally {
        Remove-Item $tmpRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# ── Build steps ───────────────────────────────────────────────────────────────
function Build-GoServer {
    Write-Step "Building Go server  (bin\server.exe)"

    $binDir = Join-Path $PSScriptRoot 'bin'
    if (-not (Test-Path $binDir)) { New-Item -ItemType Directory -Path $binDir | Out-Null }

    Push-Location $PSScriptRoot
    try {
        & go build -o bin/server.exe ./cmd/
        if ($LASTEXITCODE -ne 0) { Write-Fatal "go build failed (exit $LASTEXITCODE)" }
    } finally { Pop-Location }

    Write-Ok "bin\server.exe built"
}

function Build-Frontend {
    Write-Step "Installing npm dependencies"

    Push-Location $PSScriptRoot
    try {
        & npm install --prefer-offline
        if ($LASTEXITCODE -ne 0) { Write-Fatal "npm install failed (exit $LASTEXITCODE)" }
        Write-Ok "node_modules ready"

        Write-Step "Compiling React / TypeScript frontend  (dist\)"
        & npm run build
        if ($LASTEXITCODE -ne 0) { Write-Fatal "npm run build failed (exit $LASTEXITCODE)" }
        Write-Ok "dist\ built"
    } finally { Pop-Location }
}

function Build-Installer {
    Write-Step "Packaging Electron installer  (release\)"

    Push-Location $PSScriptRoot
    try {
        & npm run electron:build -- --win
        if ($LASTEXITCODE -ne 0) { Write-Fatal "electron-builder failed (exit $LASTEXITCODE)" }
    } finally { Pop-Location }

    $releaseDir = Join-Path $PSScriptRoot 'release'
    $installers  = Get-ChildItem $releaseDir -Filter '*.exe' -ErrorAction SilentlyContinue |
                   Where-Object { $_.Name -notmatch 'stub' }

    if ($installers) {
        Write-Ok "Installer(s) ready:"
        $installers | ForEach-Object { Write-Host "    $($_.FullName)" -ForegroundColor White }
    } else {
        Write-Warn "No .exe found in release\ — check electron-builder output above"
    }
}

# ── Entry point ───────────────────────────────────────────────────────────────
Write-Host ""
Write-Host "╔══════════════════════════════════╗" -ForegroundColor Magenta
Write-Host "║      Baraban — build script      ║" -ForegroundColor Magenta
Write-Host "╚══════════════════════════════════╝" -ForegroundColor Magenta

Ensure-Go
Ensure-Node
Ensure-PostgresBinaries
Build-GoServer
Build-Frontend
Build-Installer

Write-Host ""
Write-Host "Build complete." -ForegroundColor Green

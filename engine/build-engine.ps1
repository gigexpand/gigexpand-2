<#
.SYNOPSIS
  Build the trimmed GigExpand engine (rclone) for Windows and place it where Tauri
  expects the sidecar: src-tauri\binaries\rclone-<target-triple>.exe

.EXAMPLE
  pwsh engine/build-engine.ps1
  pwsh engine/build-engine.ps1 -Target aarch64-pc-windows-msvc
  pwsh engine/build-engine.ps1 -Prebuilt C:\tools\rclone.exe
#>
[CmdletBinding()]
param(
  [string]$Target = "",
  [string]$Prebuilt = "",
  [string]$OutDir = ""
)
$ErrorActionPreference = "Stop"

$here = $PSScriptRoot
$repo = Split-Path -Parent $here
if (-not $OutDir) { $OutDir = Join-Path $repo "src-tauri\binaries" }

$versionFile = Get-Content (Join-Path $here "VERSION")
$rcloneVersion = (($versionFile | Where-Object { $_ -match '^RCLONE_VERSION=' }) -split '=', 2)[1]
$engineVersion = (($versionFile | Where-Object { $_ -match '^ENGINE_VERSION=' }) -split '=', 2)[1]
$goMod = Get-Content (Join-Path $here "go.mod")
if (-not ($goMod -match "^require github.com/rclone/rclone $([regex]::Escape($rcloneVersion))$")) {
  throw "engine/VERSION ($rcloneVersion) does not match go.mod"
}

if (-not $Target) {
  $Target = ((rustc -vV) | Where-Object { $_ -like 'host:*' }) -replace '^host:\s*', ''
}

switch ($Target) {
  "x86_64-pc-windows-msvc"  { $goos = "windows"; $goarch = "amd64"; $ext = ".exe"; $tags = "cmount" }
  "x86_64-pc-windows-gnu"   { $goos = "windows"; $goarch = "amd64"; $ext = ".exe"; $tags = "cmount" }
  "aarch64-pc-windows-msvc" { $goos = "windows"; $goarch = "arm64"; $ext = ".exe"; $tags = "cmount" }
  "x86_64-unknown-linux-gnu" { $goos = "linux"; $goarch = "amd64"; $ext = ""; $tags = "" }
  default { throw "unsupported target triple: $Target" }
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$dest = Join-Path $OutDir "rclone-$Target$ext"

if ($Prebuilt) {
  Copy-Item -Force $Prebuilt $dest
} else {
  Write-Host "building engine $engineVersion for $Target (GOOS=$goos GOARCH=$goarch tags=$tags)"
  $env:GOOS = $goos
  $env:GOARCH = $goarch
  # cmount on Windows uses cgofuse, which loads WinFsp at run time and needs no C compiler.
  $env:CGO_ENABLED = "0"
  Push-Location $here
  try {
    $goArgs = @("build", "-trimpath")
    if ($tags) { $goArgs += @("-tags", $tags) }
    $goArgs += @("-ldflags", "-s -w -X github.com/rclone/rclone/fs.Version=$engineVersion", "-o", $dest, ".")
    & go @goArgs
    if ($LASTEXITCODE -ne 0) { throw "go build failed with exit code $LASTEXITCODE" }
  } finally {
    Pop-Location
    Remove-Item Env:GOOS, Env:GOARCH, Env:CGO_ENABLED -ErrorAction SilentlyContinue
  }
}

Write-Host "engine installed: $dest"
if ($goos -eq "windows" -and $IsWindows -ne $false) { & $dest version | Select-Object -First 1 }

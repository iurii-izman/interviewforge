<#
.SYNOPSIS
  Copy a tail of the Deepgram runtime log into repo-local evidence/ for bug reports (no secrets intended in log).

.DESCRIPTION
  Source log: %LOCALAPPDATA%\com.interviewforge.app\logs\deepgram-runtime.log
  Default out: <repo>/evidence/deepgram-runtime-<utc>.log.txt

  Typical flow: reproduce under `pnpm tauri dev`, then run this once.

.EXAMPLE
  pwsh -File scripts/deepgram-runtime-evidence.ps1
.EXAMPLE
  pwsh -File scripts/deepgram-runtime-evidence.ps1 -Lines 400 -OutputDir C:\Temp\if-evidence
#>
param(
  [int]$Lines = 200,
  [string]$OutputDir = "",
  [string]$LogPath = ""
)

$ErrorActionPreference = "Stop"

if (-not $LogPath) {
  $LogPath = Join-Path $env:LOCALAPPDATA "com.interviewforge.app\logs\deepgram-runtime.log"
}

$repoRoot = Split-Path $PSScriptRoot -Parent
if (-not $OutputDir) {
  $OutputDir = Join-Path $repoRoot "evidence"
}

$stamp = (Get-Date).ToUniversalTime().ToString("yyyyMMdd-HHmmss")
$outFile = Join-Path $OutputDir "deepgram-runtime-$stamp.log.txt"

Write-Output "## Deepgram runtime evidence (DG-03)"
Write-Output "Source log: $LogPath"
Write-Output "Tail lines: $Lines"

if (-not (Test-Path $LogPath)) {
  Write-Output ""
  Write-Output "Log not found. Reproduce first: pnpm tauri dev -> Live -> Start Deepgram STT, then re-run."
  exit 1
}

New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

$utc = (Get-Date).ToUniversalTime().ToString("o")
$header = @"
# InterviewForge — Deepgram runtime log excerpt
# collected_utc: $utc
# source_path: $LogPath
# tail_lines: $Lines
# note: Log lines are prefixed with [deepgram] in the file. Do not paste API keys if you edit this file.

"@
Set-Content -LiteralPath $outFile -Value $header -Encoding utf8
Get-Content -LiteralPath $LogPath -Tail $Lines | Add-Content -LiteralPath $outFile -Encoding utf8

Write-Output "Wrote: $outFile"
Write-Output ""
Write-Output "Attach the file to an issue with: UI status phase, session id (short), and whether WASAPI loopback was on."

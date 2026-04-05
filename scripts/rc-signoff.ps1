param(
  [switch]$TauriBuild
)

$ErrorActionPreference = "Stop"
$Root = Split-Path $PSScriptRoot -Parent
Set-Location $Root

function Invoke-Pnpm {
  param(
    [string]$Label,
    [string[]]$PnpmArgs
  )
  Write-Host ""
  Write-Host "=== $Label ===" -ForegroundColor Cyan
  & pnpm @PnpmArgs
  if ($LASTEXITCODE -ne 0) {
    Write-Host "FAILED: $Label (exit $LASTEXITCODE)" -ForegroundColor Red
    exit $LASTEXITCODE
  }
}

Invoke-Pnpm "pnpm run rust:deps" @("run", "rust:deps")
Invoke-Pnpm "pnpm run verify" @("run", "verify")
Invoke-Pnpm "pnpm run promptfoo:eval:full" @("run", "promptfoo:eval:full")
Invoke-Pnpm "pnpm run observability:report" @("run", "observability:report")

Write-Host ""
Write-Host "=== runtime-b02-report.ps1 ===" -ForegroundColor Cyan
$b02 = Join-Path $PSScriptRoot "runtime-b02-report.ps1"
& pwsh -NoLogo -NoProfile -File $b02
if ($LASTEXITCODE -ne 0) {
  Write-Host "FAILED: runtime-b02-report.ps1 (exit $LASTEXITCODE)" -ForegroundColor Red
  exit $LASTEXITCODE
}

if ($TauriBuild) {
  Invoke-Pnpm "pnpm tauri build" @("tauri", "build")
  Write-Host ""
  Write-Host "=== tauri-build-report.ps1 ===" -ForegroundColor Cyan
  $report = Join-Path $PSScriptRoot "tauri-build-report.ps1"
  & pwsh -NoLogo -NoProfile -File $report
  if ($LASTEXITCODE -ne 0) {
    Write-Host "FAILED: tauri-build-report.ps1 (exit $LASTEXITCODE)" -ForegroundColor Red
    exit $LASTEXITCODE
  }
}

Write-Host ""
Write-Host "RC sign-off chain completed successfully." -ForegroundColor Green
exit 0

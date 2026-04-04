<#
.SYNOPSIS
  Print the last N lines of the Deepgram runtime log (local file only).

.EXAMPLE
  pwsh -File scripts/deepgram-log-tail.ps1 -Lines 120
.EXAMPLE
  pwsh -File scripts/deepgram-log-tail.ps1 -Follow
#>
param(
  [int]$Lines = 80,
  [string]$LogPath = "",
  [switch]$ShowPath,
  [switch]$Follow
)

if (-not $LogPath) {
  $LogPath = Join-Path $env:LOCALAPPDATA "com.interviewforge.app\logs\deepgram-runtime.log"
}

if ($ShowPath) {
  Write-Output "# path: $LogPath"
}

if (-not (Test-Path $LogPath)) {
  Write-Output "Deepgram log not found: $LogPath"
  Write-Output "Hint: run the app under Tauri and start Deepgram once, or see docs/runtime-bringup.md (Deepgram diagnostics)."
  exit 1
}

if ($Follow) {
  Get-Content -LiteralPath $LogPath -Wait -Tail $Lines
} else {
  Get-Content -LiteralPath $LogPath -Tail $Lines
}

# Human-readable observability env snapshot (Process / User / Machine).
# Does not read .env files — for VITE_SENTRY_DSN in .env.local, run pnpm observability:report.

$varsToCheck = @(
  "LANGFUSE_PUBLIC_KEY",
  "LANGFUSE_SECRET_KEY",
  "LANGFUSE_BASE_URL",
  "SENTRY_DSN",
  "VITE_SENTRY_DSN",
  "SENTRY_AUTH_TOKEN",
  "SENTRY_ORG",
  "SENTRY_PROJECT"
)

function Get-EnvPresence {
  param([string]$Name)
  $processValue = [System.Environment]::GetEnvironmentVariable($Name, "Process")
  $userValue = [System.Environment]::GetEnvironmentVariable($Name, "User")
  $machineValue = [System.Environment]::GetEnvironmentVariable($Name, "Machine")
  $p = -not [string]::IsNullOrWhiteSpace($processValue)
  $u = -not [string]::IsNullOrWhiteSpace($userValue)
  $m = -not [string]::IsNullOrWhiteSpace($machineValue)
  return @{
    Any = $p -or $u -or $m
    Scopes = @(
      $(if ($p) { "Process" }),
      $(if ($u) { "User" }),
      $(if ($m) { "Machine" })
    ) | Where-Object { $_ }
  }
}

foreach ($name in $varsToCheck) {
  $pr = Get-EnvPresence $name
  if (-not $pr.Any) {
    Write-Host "$name=MISSING"
  } else {
    Write-Host "$name=SET ($([string]::Join(', ', $pr.Scopes)))"
  }
}

$lfPub = (Get-EnvPresence "LANGFUSE_PUBLIC_KEY").Any
$lfSec = (Get-EnvPresence "LANGFUSE_SECRET_KEY").Any
$lfBase = (Get-EnvPresence "LANGFUSE_BASE_URL").Any
$nLf = 0
if ($lfPub) { $nLf++ }
if ($lfSec) { $nLf++ }
if ($lfBase) { $nLf++ }
$langfuse = if ($nLf -eq 3) { "configured" } elseif ($nLf -eq 0) { "missing" } else { "partially_configured" }

$sentryRust = (Get-EnvPresence "SENTRY_DSN").Any
$sentryVite = (Get-EnvPresence "VITE_SENTRY_DSN").Any
# Without parsing .env*, frontend rollup is env-only here (stricter than report).
$frontendHint = $sentryVite
$sentry = if ($sentryRust -and $frontendHint) {
  "configured"
} elseif (-not $sentryRust -and -not $frontendHint) {
  "missing"
} else {
  "partially_configured"
}

$overall = if ($langfuse -eq "configured" -and $sentry -eq "configured") {
  "configured"
} elseif ($langfuse -eq "missing" -and $sentry -eq "missing") {
  "missing"
} else {
  "partially_configured"
}

Write-Host ""
Write-Host "=== Roll-up (env vars only; use pnpm observability:report for .env* Vite DSN hints) ===" -ForegroundColor Cyan
Write-Host "Langfuse: $langfuse"
Write-Host "Sentry (rust env + VITE_SENTRY_DSN env): $sentry"
Write-Host "Overall (combined): $overall"
Write-Host "JSON snapshot + recommended_next_steps: pnpm observability:report"

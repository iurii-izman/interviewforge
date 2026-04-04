# Quick human-readable observability env snapshot (Process / User / Machine).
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

foreach ($name in $varsToCheck) {
  $processValue = [System.Environment]::GetEnvironmentVariable($name, "Process")
  $userValue = [System.Environment]::GetEnvironmentVariable($name, "User")
  $machineValue = [System.Environment]::GetEnvironmentVariable($name, "Machine")

  $p = -not [string]::IsNullOrWhiteSpace($processValue)
  $u = -not [string]::IsNullOrWhiteSpace($userValue)
  $m = -not [string]::IsNullOrWhiteSpace($machineValue)
  $any = $p -or $u -or $m

  if (-not $any) {
    Write-Host "$name=MISSING"
  } else {
    $scopes = @()
    if ($p) { $scopes += "Process" }
    if ($u) { $scopes += "User" }
    if ($m) { $scopes += "Machine" }
    Write-Host "$name=SET ($([string]::Join(', ', $scopes)))"
  }
}

param(
  [string]$SessionId = "",
  [switch]$WriteReport
)

$report = [ordered]@{
  generated_at = (Get-Date).ToString("s")
  session_id = if ($SessionId) { $SessionId } else { $null }
  sentry = [ordered]@{
    rust_dsn_present = [bool]$env:SENTRY_DSN
    frontend_dsn_present = [bool]$env:VITE_SENTRY_DSN
    auth_token_present = [bool]$env:SENTRY_AUTH_TOKEN
    org_present = [bool]$env:SENTRY_ORG
    project_present = [bool]$env:SENTRY_PROJECT
    status = if ($env:SENTRY_DSN -or $env:VITE_SENTRY_DSN) { "configured" } else { "not_configured" }
  }
  langfuse = [ordered]@{
    public_key_present = [bool]$env:LANGFUSE_PUBLIC_KEY
    secret_key_present = [bool]$env:LANGFUSE_SECRET_KEY
    base_url_present = [bool]$env:LANGFUSE_BASE_URL
    status = if ($env:LANGFUSE_PUBLIC_KEY -and $env:LANGFUSE_SECRET_KEY -and $env:LANGFUSE_BASE_URL) { "configured" } else { "not_configured" }
    note = if ($SessionId -and $env:LANGFUSE_BASE_URL) { "Inspect traces for sessionId '$SessionId' in Langfuse UI." } else { "Set -SessionId for targeted release-candidate trace inspection." }
  }
  notes = @(
    "This script is non-blocking by design.",
    "Use it in release-candidate or nightly runs after live/practice flows have produced real LLM traffic.",
    "Frontend Sentry verification is configuration-level here; use a controlled dev error if you need a live capture test."
  )
}

$json = $report | ConvertTo-Json -Depth 6
Write-Output $json

if ($WriteReport) {
  $targetDir = Join-Path (Get-Location) "reports"
  if (-not (Test-Path $targetDir)) {
    New-Item -ItemType Directory -Path $targetDir | Out-Null
  }
  $target = Join-Path $targetDir "observability-report.json"
  Set-Content -LiteralPath $target -Value $json -Encoding utf8
  Write-Output "Report written to $target"
}


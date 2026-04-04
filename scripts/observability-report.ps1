param(
  [string]$SessionId = "",
  [switch]$WriteReport
)

function Get-EnvPresence {
  param([string]$Name)

  $processValue = [System.Environment]::GetEnvironmentVariable($Name, "Process")
  $userValue = [System.Environment]::GetEnvironmentVariable($Name, "User")
  $machineValue = [System.Environment]::GetEnvironmentVariable($Name, "Machine")

  return [ordered]@{
    process = -not [string]::IsNullOrWhiteSpace($processValue)
    user = -not [string]::IsNullOrWhiteSpace($userValue)
    machine = -not [string]::IsNullOrWhiteSpace($machineValue)
    any = (
      -not [string]::IsNullOrWhiteSpace($processValue) -or
      -not [string]::IsNullOrWhiteSpace($userValue) -or
      -not [string]::IsNullOrWhiteSpace($machineValue)
    )
  }
}

function Get-ViteSentryDsnDotenvFiles {
  param([string]$RepoRoot)

  $relativeNames = @(".env.local", ".env", ".env.development.local", ".env.development")
  $found = New-Object System.Collections.Generic.List[string]

  foreach ($rel in $relativeNames) {
    $path = Join-Path $RepoRoot $rel
    if (-not (Test-Path -LiteralPath $path)) {
      continue
    }
    $lines = Get-Content -LiteralPath $path -ErrorAction SilentlyContinue
    foreach ($line in $lines) {
      if ($line -match "^\s*#") {
        continue
      }
      if ($line -match "^\s*VITE_SENTRY_DSN\s*=\s*(.+)$") {
        $val = $matches[1].Trim().Trim('"').Trim("'")
        if (-not [string]::IsNullOrWhiteSpace($val)) {
          $found.Add($rel)
          break
        }
      }
    }
  }

  return @($found)
}

$repoRoot = Get-Location

$sentryRust = Get-EnvPresence "SENTRY_DSN"
$sentryVite = Get-EnvPresence "VITE_SENTRY_DSN"
# Always an array (PS may unwrap a single string from the function return).
$viteDotenvFiles = @(Get-ViteSentryDsnDotenvFiles -RepoRoot $repoRoot)
$frontendMayInit = $sentryVite.any -or ($viteDotenvFiles.Length -gt 0)

$sentryStatusDetail = if ($sentryRust.any -and $frontendMayInit) {
  "rust_and_frontend_sources_detected"
} elseif ($sentryRust.any) {
  "rust_only"
} elseif ($frontendMayInit) {
  "frontend_only"
} else {
  "no_runtime_dsns_detected"
}

$sentryLegacyConfigured = ($sentryRust.any -or $sentryVite.any -or ($viteDotenvFiles.Count -gt 0))

$report = [ordered]@{
  generated_at = (Get-Date).ToString("s")
  session_id = if ($SessionId) { $SessionId } else { $null }
  report_scope = [ordered]@{
    purpose = "configuration snapshot only; does not prove events arrived in Sentry or Langfuse"
    shell_note = "DSN presence is merged from Process/User/Machine where noted; Vite reads .env* at dev/build time independently of this shell"
  }
  sentry = [ordered]@{
    rust_dsn_environment = $sentryRust
    frontend_dsn_environment = $sentryVite
    frontend_dsn_dotenv_files = @($viteDotenvFiles)
    rust_dsn_present = $sentryRust.any
    frontend_dsn_present = $sentryVite.any
    frontend_may_initialize = $frontendMayInit
    auth_token_present = (Get-EnvPresence "SENTRY_AUTH_TOKEN").any
    org_present = (Get-EnvPresence "SENTRY_ORG").any
    project_present = (Get-EnvPresence "SENTRY_PROJECT").any
    status = if ($sentryLegacyConfigured) { "configured" } else { "not_configured" }
    status_detail = $sentryStatusDetail
  }
  langfuse = [ordered]@{
    public_key_environment = (Get-EnvPresence "LANGFUSE_PUBLIC_KEY")
    secret_key_environment = (Get-EnvPresence "LANGFUSE_SECRET_KEY")
    base_url_environment = (Get-EnvPresence "LANGFUSE_BASE_URL")
    public_key_present = (Get-EnvPresence "LANGFUSE_PUBLIC_KEY").any
    secret_key_present = (Get-EnvPresence "LANGFUSE_SECRET_KEY").any
    base_url_present = (Get-EnvPresence "LANGFUSE_BASE_URL").any
    status = if (
      (Get-EnvPresence "LANGFUSE_PUBLIC_KEY").any -and
      (Get-EnvPresence "LANGFUSE_SECRET_KEY").any -and
      (Get-EnvPresence "LANGFUSE_BASE_URL").any
    ) { "configured" } else { "not_configured" }
    note = if ($SessionId -and (Get-EnvPresence "LANGFUSE_BASE_URL").any) {
      "Inspect traces for sessionId '$SessionId' in Langfuse UI (manual); this script does not query the API."
    } else {
      "Set -SessionId for a reminder string when doing release-candidate trace inspection in Langfuse UI."
    }
    taxonomy = [ordered]@{
      source_file = "src-tauri/src/observability.rs"
      ingestion = "POST {LANGFUSE_BASE_URL}/api/public/ingestion batch: trace-create + generation-create"
      path_type_values = @("hint_fast", "hint_deep", "classifier")
      trace_name_field = "name equals path_type"
      session_grouping_field = "sessionId"
      generation_cost_field = "costDetails.total (USD estimate)"
      generation_usage_fields = @("usage.promptTokens", "usage.completionTokens", "usage.totalTokens")
      metadata_keys = @("provider", "model", "pathType", "detectedQuestionId")
      environment_values = @("development", "production")
      doc = "docs/langfuse.md"
    }
  }
  notes = @(
    "Non-blocking: missing keys never prevent local dev or core app flows.",
    "Sentry: Rust uses SENTRY_DSN at process startup; browser uses VITE_SENTRY_DSN baked by Vite from .env* or env at build/dev time.",
    "Proving delivery still requires Sentry/Langfuse dashboard review or a controlled test event — not this JSON.",
    "SENTRY_ORG / SENTRY_PROJECT / SENTRY_AUTH_TOKEN support CLI and release tooling; they do not enable runtime capture by themselves."
  )
}

$json = $report | ConvertTo-Json -Depth 8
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

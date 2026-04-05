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
$sentryAuth = Get-EnvPresence "SENTRY_AUTH_TOKEN"
$sentryOrg = Get-EnvPresence "SENTRY_ORG"
$sentryProj = Get-EnvPresence "SENTRY_PROJECT"

$lfPub = Get-EnvPresence "LANGFUSE_PUBLIC_KEY"
$lfSec = Get-EnvPresence "LANGFUSE_SECRET_KEY"
$lfBase = Get-EnvPresence "LANGFUSE_BASE_URL"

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

$sentryRollup = if ($sentryRust.any -and $frontendMayInit) {
  "configured"
} elseif (-not $sentryRust.any -and -not $frontendMayInit) {
  "missing"
} else {
  "partially_configured"
}

$lfSetCount = 0
if ($lfPub.any) { $lfSetCount++ }
if ($lfSec.any) { $lfSetCount++ }
if ($lfBase.any) { $lfSetCount++ }

$langfuseRollup = if ($lfSetCount -eq 3) {
  "configured"
} elseif ($lfSetCount -eq 0) {
  "missing"
} else {
  "partially_configured"
}

$langfuseMissingKeys = @()
if (-not $lfPub.any) { $langfuseMissingKeys += "LANGFUSE_PUBLIC_KEY" }
if (-not $lfSec.any) { $langfuseMissingKeys += "LANGFUSE_SECRET_KEY" }
if (-not $lfBase.any) { $langfuseMissingKeys += "LANGFUSE_BASE_URL" }

$overall = if ($langfuseRollup -eq "configured" -and $sentryRollup -eq "configured") {
  "configured"
} elseif ($langfuseRollup -eq "missing" -and $sentryRollup -eq "missing") {
  "missing"
} else {
  "partially_configured"
}

$recommended = New-Object System.Collections.Generic.List[string]
if ($langfuseRollup -ne "configured") {
  $recommended.Add("Langfuse: set all three LANGFUSE_* vars for trace ingestion (see docs/langfuse.md). Missing: $($langfuseMissingKeys -join ', ')")
}
if ($sentryRollup -eq "partially_configured") {
  $recommended.Add("Sentry: add missing DSN layer — native needs SENTRY_DSN; browser needs VITE_SENTRY_DSN (or .env* for Vite) per docs/sentry.md.")
}
if ($sentryRollup -eq "missing") {
  $recommended.Add("Sentry: optional — set SENTRY_DSN and/or VITE_SENTRY_DSN to enable crash capture (docs/sentry.md).")
}
if (-not $sentryAuth.any -and ($sentryOrg.any -or $sentryProj.any)) {
  $recommended.Add("Sentry CLI vars present without SENTRY_AUTH_TOKEN — source maps/releases may be incomplete.")
}

$report = [ordered]@{
  generated_at = (Get-Date).ToString("s")
  session_id = if ($SessionId) { $SessionId } else { $null }
  observability_roll_up = [ordered]@{
    overall_status = $overall
    langfuse = $langfuseRollup
    sentry = $sentryRollup
    langfuse_missing_keys = @($langfuseMissingKeys)
    interpretation = "configured = ready for that product; partially_configured = incomplete env; missing = no vars detected in Process/User/Machine (and no VITE_SENTRY_DSN in scanned .env*)"
  }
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
    auth_token_present = $sentryAuth.any
    org_present = $sentryOrg.any
    project_present = $sentryProj.any
    status = $sentryRollup
    status_detail = $sentryStatusDetail
    legacy_any_source = $sentryLegacyConfigured
    code_paths = [ordered]@{
      rust_init = "src-tauri/src/observability.rs init_runtime()"
      rust_llm_failure = "on_llm_transport_failure → tags llm.failure_kind, llm.failure_code, llm.path_type, app.session_id"
      browser_init = "src/sentry.ts initFrontendSentry() from src/index.tsx"
      browser_tags = @("app.layer=frontend", "runtime.layer=browser")
      rust_tags_default = @("app.layer=tauri", "runtime.layer=rust")
    }
  }
  langfuse = [ordered]@{
    public_key_environment = $lfPub
    secret_key_environment = $lfSec
    base_url_environment = $lfBase
    public_key_present = $lfPub.any
    secret_key_present = $lfSec.any
    base_url_present = $lfBase.any
    status = $langfuseRollup
    missing_keys = @($langfuseMissingKeys)
    note = if ($SessionId -and $lfBase.any) {
      "Inspect traces for sessionId '$SessionId' in Langfuse UI (manual); this script does not query the API."
    } else {
      "Set -SessionId for a reminder string when doing release-candidate trace inspection in Langfuse UI."
    }
    taxonomy = [ordered]@{
      source_file = "src-tauri/src/observability.rs"
      ingestion = "POST {LANGFUSE_BASE_URL}/api/public/ingestion batch: trace-create + generation-create"
      obs_schema_version = 1
      path_type_values = @("hint_fast", "hint_deep", "classifier")
      trace_name_field = "name equals path_type"
      session_grouping_field = "sessionId (matches app session; Sentry llm failures use tag app.session_id)"
      generation_cost_field = "costDetails.total (USD estimate)"
      generation_usage_fields = @("usage.promptTokens", "usage.completionTokens", "usage.totalTokens")
      trace_metadata_keys = @(
        "provider", "model", "pathType", "detectedQuestionId", "correlationId",
        "outcome", "obsSchemaVersion", "appRelease", "runtimeLayer"
      )
      generation_metadata_keys = @(
        "provider", "model", "pathType", "detectedQuestionId", "correlationId",
        "outcome", "obsSchemaVersion", "appRelease", "runtimeLayer",
        "promptTokens", "completionTokens", "totalTokens", "estimatedCostUsd"
      )
      environment_values = @("development", "production")
      doc = "docs/langfuse.md"
    }
  }
  recommended_next_steps = @($recommended.ToArray())
  notes = @(
    "Non-blocking: missing keys never prevent local dev or core app flows.",
    "Sentry: Rust uses SENTRY_DSN at process startup; browser uses VITE_SENTRY_DSN baked by Vite from .env* or env at build/dev time.",
    "Proving delivery still requires Sentry/Langfuse dashboard review or a controlled test event — not this JSON.",
    "SENTRY_ORG / SENTRY_PROJECT / SENTRY_AUTH_TOKEN support CLI and release tooling; they do not enable runtime capture by themselves."
  )
}

$json = $report | ConvertTo-Json -Depth 10
Write-Output $json

if ($WriteReport) {
  $targetDir = Join-Path (Get-Location) "reports"
  if (-not (Test-Path $targetDir)) {
    New-Item -ItemType Directory -Path $targetDir | Out-Null
  }
  $target = Join-Path $targetDir "observability-report.json"
  Set-Content -LiteralPath $target -Value $json -Encoding utf8
  Write-Host "Report written to $target"
}

param(
  [string]$BaseUrl = "http://127.0.0.1:4000"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path $PSScriptRoot -Parent

function Resolve-ModelDisplay {
  param([string]$Value, [string]$FallbackLabel)
  if ([string]::IsNullOrWhiteSpace($Value)) {
    return "<empty → $FallbackLabel>"
  }
  return $Value.Trim()
}

Push-Location $RepoRoot
try {
  $gitHead = (& git rev-parse --short HEAD 2>$null)
  if (-not $gitHead) { $gitHead = "unknown" }
} finally {
  Pop-Location
}

$pkgPath = Join-Path $RepoRoot "package.json"
$pkgVersion = "unknown"
if (Test-Path -LiteralPath $pkgPath) {
  try {
    $pkg = Get-Content -LiteralPath $pkgPath -Raw -Encoding utf8 | ConvertFrom-Json
    $pkgVersion = [string]$pkg.version
  } catch {
    $pkgVersion = "unknown"
  }
}

$b02Path = Join-Path $PSScriptRoot "runtime-b02-report.ps1"
$b02Raw = & pwsh -NoLogo -NoProfile -File $b02Path -BaseUrl $BaseUrl 2>&1 | Out-String
$b02 = $null
try {
  $b02 = $b02Raw.Trim() | ConvertFrom-Json -Depth 20
} catch {
  Write-Warning "Could not parse runtime-b02-report output as JSON. Raw output follows."
  Write-Host $b02Raw
  exit 1
}

$pf = $b02.preflight
$st = $pf.settings
if ($null -eq $st) {
  $st = [ordered]@{}
}
$b02Done = [bool]$b02.b02_minimum_done
$proofLabel = if ($b02Done) { "measured" } else { "pending verification" }

$hintM = Resolve-ModelDisplay ([string]$st.default_hint_model) "DEFAULT_HINT_MODEL in litellm.rs"
$classM = Resolve-ModelDisplay ([string]$st.default_classifier_model) "DEFAULT_CLASSIFIER_MODEL in litellm.rs"
$deepM = Resolve-ModelDisplay ([string]$st.default_deep_think_model) "DEFAULT_DEEP_THINK_MODEL in litellm.rs"

$isoDate = (Get-Date).ToString("yyyy-MM-dd")
$isoTs = (Get-Date).ToString("s")

Write-Host ""
Write-Host "=== InterviewForge benchmark / routing evidence scaffold ===" -ForegroundColor Cyan
Write-Host "Generated (local): $isoTs"
Write-Host "Git HEAD:            $gitHead"
Write-Host "package.json version: $pkgVersion"
Write-Host "b02_minimum_done:    $b02Done"
Write-Host ""
$litellmUrl = if ($st.litellm_base_url) { [string]$st.litellm_base_url } else { "<n/a — settings not loaded>" }
Write-Host "LiteLLM base URL (settings): $litellmUrl"
Write-Host "Models from settings.json (empty => Rust defaults):"
Write-Host "  hint:        $hintM"
Write-Host "  classifier:  $classM"
Write-Host "  deep think:  $deepM"
Write-Host ""
Write-Host "Proxy health: $($pf.proxy.status)"
Write-Host ""

$setupProof = "Lane 3: local LiteLLM + pnpm tauri dev; mock STT -> fast hint -> Deep Think; see docs/runtime-bringup.md"
$valueProof = if ($b02Done) { "true (b02_minimum_done)" } else { "false (complete runtime-bringup first)" }

$mdRowProof = "| $isoDate | B02 runtime proof (lane 3 minimum) | $gitHead | $setupProof | $valueProof | $proofLabel |"

Write-Host "--- Markdown for docs/benchmarks.md (Results log) ---" -ForegroundColor Yellow
Write-Host ""
Write-Host "Proof row (only use label **measured** when b02_minimum_done is true on your machine):"
Write-Host $mdRowProof
Write-Host ""
Write-Host "Latency / resource row (fill Value yourself; keep **target** until you have a method + number):"
Write-Host "| $isoDate | hint first-token p50 (example) | $gitHead | mock STT + local LiteLLM; method: _e.g. DevTools timestamps_ | _ms — fill in_ | target |"
Write-Host ""
Write-Host "Environment line (optional, paste under Results log or Obsidian):"
Write-Host "OS/build: _fill_; CPU/RAM: _fill_; VPN: _fill_; upstream models (LiteLLM): _fill_"
Write-Host ""

$summary = [ordered]@{
  generated_at = $isoTs
  date = $isoDate
  git_head = $gitHead
  package_version = $pkgVersion
  b02_minimum_done = $b02Done
  suggested_results_log_label_for_proof_row = $proofLabel
  settings = [ordered]@{
    litellm_base_url = $st.litellm_base_url
    default_hint_model = $st.default_hint_model
    default_classifier_model = $st.default_classifier_model
    default_deep_think_model = $st.default_deep_think_model
    primary_language = $st.primary_language
    status = $st.status
  }
  proxy_status = $pf.proxy.status
  markdown_proof_row = $mdRowProof
}

$summary | ConvertTo-Json -Depth 8
exit 0

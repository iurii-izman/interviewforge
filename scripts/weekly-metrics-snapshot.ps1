# Weekly engineering metrics snapshot — no paid services; stdout JSON.
# Optional: -Save writes to reports/weekly-metrics-YYYY-MM-DD.json (see .gitignore).
# Does not run full pnpm verify by default (heavy). Use -RunVerify at your own cost.

param(
  [switch]$Save,
  [switch]$RunVerify,
  [switch]$RunPromptfooCompact,
  [string]$Notes = ""
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$isoDate = (Get-Date).ToString("yyyy-MM-dd")
$isoTs = (Get-Date).ToString("s")

$head = (& git -C $repoRoot rev-parse --short HEAD 2>$null)
if (-not $head) { $head = "unknown" }

$pkgVersion = "unknown"
try {
  $pkg = Get-Content (Join-Path $repoRoot "package.json") -Raw -Encoding utf8 | ConvertFrom-Json
  $pkgVersion = [string]$pkg.version
} catch {}

$branch = (& git -C $repoRoot rev-parse --abbrev-ref HEAD 2>$null)
if (-not $branch) { $branch = "unknown" }

# Best-effort: observability JSON (no secrets in output beyond env presence flags)
$obsJson = $null
try {
  $obsRaw = & pwsh -NoLogo -NoProfile -File (Join-Path $repoRoot "scripts/observability-report.ps1") 2>&1 | Out-String
  $obsJson = $obsRaw.Trim() | ConvertFrom-Json -Depth 12
} catch {
  $obsJson = @{ parse_error = $true }
}

$litellm = @{ ok = $false; error = $null }
try {
  & pwsh -NoLogo -NoProfile -File (Join-Path $repoRoot "scripts/litellm-health.ps1") *> $null
  $litellm.ok = ($LASTEXITCODE -eq 0)
} catch {
  $litellm.error = $_.Exception.Message
}

$verify = @{ ran = $false; exit_code = $null }
if ($RunVerify) {
  $verify.ran = $true
  & pnpm verify
  $verify.exit_code = $LASTEXITCODE
}

$promptfoo = @{ ran = $false; exit_code = $null }
if ($RunPromptfooCompact) {
  $promptfoo.ran = $true
  & pnpm promptfoo:eval
  $promptfoo.exit_code = $LASTEXITCODE
}

$snapshot = [ordered]@{
  schema = "interviewforge.weekly_metrics.v1"
  generated_at = $isoTs
  week_date = $isoDate
  git = [ordered]@{ head = $head; branch = $branch }
  package_version = $pkgVersion
  observability_report = $obsJson
  litellm_health = $litellm
  verify = $verify
  promptfoo_compact = $promptfoo
  notes = if ($Notes) { $Notes } else { $null }
  doc_links = @(
    "docs/engineering-metrics.md",
    "docs/weekly-benchmark-loop.md",
    "docs/benchmarks.md",
    "docs/model-task-scorecard.md"
  )
}

$out = $snapshot | ConvertTo-Json -Depth 20
Write-Output $out

if ($Save) {
  $dir = Join-Path $repoRoot "reports"
  if (-not (Test-Path $dir)) {
    New-Item -ItemType Directory -Path $dir | Out-Null
  }
  $path = Join-Path $dir "weekly-metrics-$isoDate.json"
  Set-Content -LiteralPath $path -Value $out -Encoding utf8
  Write-Host "Wrote $path" -ForegroundColor DarkGray
}

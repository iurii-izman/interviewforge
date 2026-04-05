$ErrorActionPreference = "Stop"
$Root = Split-Path $PSScriptRoot -Parent
$bundleRoot = Join-Path $Root "src-tauri/target/release/bundle"
$tauriConfigPath = Join-Path $Root "src-tauri/tauri.conf.json"
$selectedVersion = $null

if (Test-Path -LiteralPath $tauriConfigPath) {
  try {
    $tauriConfig = Get-Content -LiteralPath $tauriConfigPath -Raw | ConvertFrom-Json -ErrorAction Stop
    if ($tauriConfig.version) {
      $selectedVersion = [string]$tauriConfig.version
    }
  } catch {
    $selectedVersion = $null
  }
}

$report = [ordered]@{
  schema = "interviewforge.tauri_bundle_report.v1"
  repo_root = $Root
  bundle_root = $bundleRoot
  bundle_root_exists = Test-Path -LiteralPath $bundleRoot
  selected_version = $selectedVersion
  generated_at_utc = (Get-Date).ToUniversalTime().ToString("o")
  artifacts = @()
}

if (-not $report.bundle_root_exists) {
  $report.warning = "bundle directory missing; run pnpm tauri build first"
  $report | ConvertTo-Json -Depth 8
  exit 0
}

$allArtifacts = Get-ChildItem -LiteralPath $bundleRoot -Recurse -File -ErrorAction Stop
$artifactsToReport = $allArtifacts

if ($selectedVersion) {
  $versionPattern = "*$selectedVersion*"
  $matchingArtifacts = $allArtifacts | Where-Object { $_.Name -like $versionPattern }
  if ($matchingArtifacts.Count -gt 0) {
    $artifactsToReport = $matchingArtifacts
    $report.selection_mode = "current_version_only"
  } else {
    $report.selection_mode = "all_artifacts_no_current_version_match"
  }
} else {
  $report.selection_mode = "all_artifacts_no_version_detected"
}

$artifactsToReport |
  ForEach-Object {
    $report.artifacts += [ordered]@{
      relative_path = $_.FullName.Substring($bundleRoot.Length).TrimStart("\", "/")
      size_bytes = $_.Length
      last_write_time_utc = $_.LastWriteTimeUtc.ToString("o")
    }
  }

$report.artifact_count = $report.artifacts.Count
$report | ConvertTo-Json -Depth 8
exit 0

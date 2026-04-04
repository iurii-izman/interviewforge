$ErrorActionPreference = "Stop"
$Root = Split-Path $PSScriptRoot -Parent
$bundleRoot = Join-Path $Root "src-tauri/target/release/bundle"

$report = [ordered]@{
  schema = "interviewforge.tauri_bundle_report.v1"
  repo_root = $Root
  bundle_root = $bundleRoot
  bundle_root_exists = Test-Path -LiteralPath $bundleRoot
  generated_at_utc = (Get-Date).ToUniversalTime().ToString("o")
  artifacts = @()
}

if (-not $report.bundle_root_exists) {
  $report.warning = "bundle directory missing; run pnpm tauri build first"
  $report | ConvertTo-Json -Depth 8
  exit 0
}

Get-ChildItem -LiteralPath $bundleRoot -Recurse -File -ErrorAction Stop |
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

# Report-only: summarize .cursor/mcp.local.json server ids (no secret values).
# Does not start MCP or call the network.

$ErrorActionPreference = "Stop"

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$localJson = Join-Path $repoRoot ".cursor/mcp.local.json"

$extendedCanonical = @(
  "filesystem",
  "memory",
  "sqlite-dev",
  "obsidian",
  "sentry-workstation"
)

Write-Host "=== MCP local report (repo: $repoRoot) ==="
Write-Host ""

if (-not (Test-Path $localJson)) {
  Write-Host "[INFO] .cursor/mcp.local.json not found."
  Write-Host "       Start from .cursor/mcp.local.example.json (GitHub PAT) and/or"
  Write-Host "       .cursor/mcp.local.extended.example.json (optional workstation servers)."
  Write-Host "       See docs/mcp-setup.md and docs/mcp-local-recipes.md."
  Write-Host ""
  Write-Host "Result: OK (nothing to report)"
  exit 0
}

try {
  $local = Get-Content -Raw -Path $localJson | ConvertFrom-Json
} catch {
  Write-Host "[FAIL] Invalid JSON: $localJson — $($_.Exception.Message)"
  exit 1
}

$servers = $local.mcpServers
if (-not $servers) {
  Write-Host "[WARN] mcp.local.json has no mcpServers object."
  Write-Host "Result: OK with warnings"
  exit 0
}

$ids = @($servers.PSObject.Properties.Name | Sort-Object)
Write-Host "[INFO] Server ids in mcp.local.json ($($ids.Count)):"
foreach ($id in $ids) {
  Write-Host "       - $id"
}

Write-Host ""
$foundExtended = @()
foreach ($c in $extendedCanonical) {
  if ($ids -contains $c) {
    $foundExtended += $c
  }
}
if ($foundExtended.Count -gt 0) {
  Write-Host "[INFO] Canonical extended ids present: $($foundExtended -join ', ')"
} else {
  Write-Host "[INFO] No canonical extended ids (filesystem, memory, sqlite-dev, obsidian, sentry-workstation)."
}

Write-Host ""
Write-Host "[INFO] Env blocks may exist on some servers; values are not shown."
Write-Host "Result: OK"
exit 0

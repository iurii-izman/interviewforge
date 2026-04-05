# Report-only sanity for .cursor/mcp.local.json: valid JSON, placeholder warnings.
# Does not print env values. Exit 0 unless JSON is invalid (exit 1).

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$path = Join-Path $repoRoot ".cursor/mcp.local.json"

if (-not (Test-Path -LiteralPath $path)) {
  Write-Host "[OK] No .cursor/mcp.local.json (optional)."
  exit 0
}

try {
  $cfg = Get-Content -LiteralPath $path -Raw -Encoding utf8 | ConvertFrom-Json
} catch {
  Write-Host "[FAIL] Invalid JSON: $path — $($_.Exception.Message)"
  exit 1
}

$servers = $cfg.mcpServers
if (-not $servers) {
  Write-Host "[WARN] mcp.local.json has no mcpServers object."
  exit 0
}

$warn = $false
foreach ($prop in $servers.PSObject.Properties) {
  $id = $prop.Name
  $srv = $prop.Value
  $args = @()
  if ($srv.args) {
    $args = @($srv.args)
  }
  foreach ($a in $args) {
    if ($a -is [string] -and $a -match "REPLACE_") {
      Write-Host "[WARN] Server '$id' args still contain placeholder token: $a"
      $warn = $true
    }
  }
  if ($srv.env) {
    $gh = $srv.env.GITHUB_PERSONAL_ACCESS_TOKEN
    if ($gh -eq "YOUR_GITHUB_PAT") {
      Write-Host "[WARN] Server '$id' still uses placeholder YOUR_GITHUB_PAT."
      $warn = $true
    }
  }
}

if ($warn) {
  Write-Host "[OK] mcp.local.json parsed; address warnings above before relying on MCP auth."
} else {
  Write-Host "[OK] mcp.local.json parsed; no common placeholder warnings."
}
exit 0

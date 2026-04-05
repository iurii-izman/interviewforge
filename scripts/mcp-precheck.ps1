# MCP workstation precheck: toolchain + baseline JSON validity.
# Does not call npm registry or start MCP servers (no network required).
# Optional: validates .cursor/mcp.local.json shape if present — does not print file contents.

$ErrorActionPreference = "Stop"

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $repoRoot

$fail = $false
$warn = $false

function Test-CmdOnPath([string]$Name) {
  return $null -ne (Get-Command $Name -ErrorAction SilentlyContinue)
}

Write-Host "=== MCP precheck (repo: $repoRoot) ==="

# Toolchain
if (-not (Test-CmdOnPath "node")) {
  Write-Host "[FAIL] node not found on PATH. Install Node.js LTS (see .nvmrc / package.json engines)."
  $fail = $true
} else {
  $nv = (node --version).Trim()
  Write-Host "[OK]   node $nv"
}

if (-not (Test-CmdOnPath "npx")) {
  Write-Host "[FAIL] npx not found (bundled with Node). Fix Node installation."
  $fail = $true
} else {
  Write-Host "[OK]   npx available"
}

if (-not (Test-CmdOnPath "pnpm")) {
  Write-Host "[WARN] pnpm not on PATH. Repo expects pnpm (packageManager in package.json). Install: https://pnpm.io/installation"
  $warn = $true
} else {
  Write-Host "[OK]   pnpm $((pnpm -v).Trim())"
}

# Baseline JSON
$mcpJson = Join-Path $repoRoot ".cursor/mcp.json"
$exampleJson = Join-Path $repoRoot ".cursor/mcp.local.example.json"
$extendedExampleJson = Join-Path $repoRoot ".cursor/mcp.local.extended.example.json"
$localJson = Join-Path $repoRoot ".cursor/mcp.local.json"

$extendedCanonical = @(
  "filesystem",
  "memory",
  "sqlite-dev",
  "obsidian",
  "sentry-workstation"
)

foreach ($path in @($mcpJson, $exampleJson, $extendedExampleJson)) {
  if (-not (Test-Path $path)) {
    Write-Host "[FAIL] missing $path"
    $fail = $true
    continue
  }
  try {
    $null = Get-Content -Raw -Path $path | ConvertFrom-Json
    Write-Host "[OK]   valid JSON: $path"
  } catch {
    Write-Host "[FAIL] invalid JSON: $path — $($_.Exception.Message)"
    $fail = $true
  }
}

if (Test-Path $localJson) {
  try {
    $local = Get-Content -Raw -Path $localJson | ConvertFrom-Json
    Write-Host "[OK]   valid JSON: .cursor/mcp.local.json (contents not shown)"
    $gh = $local.mcpServers.github
    if ($gh -and $gh.PSObject.Properties["env"]) {
      $tok = $gh.env.GITHUB_PERSONAL_ACCESS_TOKEN
      if ($tok -eq "YOUR_GITHUB_PAT") {
        Write-Host "[WARN] mcp.local.json still has placeholder YOUR_GITHUB_PAT for GitHub MCP."
        $warn = $true
      }
    }
    $localIds = @()
    if ($local.mcpServers) {
      $localIds = @($local.mcpServers.PSObject.Properties.Name)
    }
    $extFound = @()
    foreach ($c in $extendedCanonical) {
      if ($localIds -contains $c) {
        $extFound += $c
      }
    }
    if ($extFound.Count -gt 0) {
      Write-Host "[INFO] mcp.local.json defines canonical extended ids: $($extFound -join ', ')"
    }
  } catch {
    Write-Host "[FAIL] invalid JSON: .cursor/mcp.local.json — $($_.Exception.Message)"
    $fail = $true
  }
} else {
  Write-Host "[INFO] .cursor/mcp.local.json absent (optional; use for GitHub PAT — see docs/mcp-local-recipes.md)"
}

# Expected baseline server ids (must match .cursor/mcp.json); committed baseline must not use env (secrets belong in mcp.local.json)
if (-not $fail -and (Test-Path $mcpJson)) {
  $cfg = Get-Content -Raw -Path $mcpJson | ConvertFrom-Json
  $required = @("context7", "github", "linear", "playwright")
  $ids = @($cfg.mcpServers.PSObject.Properties.Name)
  foreach ($id in $required) {
    if ($ids -notcontains $id) {
      Write-Host "[FAIL] .cursor/mcp.json missing mcpServers.$id"
      $fail = $true
    }
  }
  foreach ($prop in $cfg.mcpServers.PSObject.Properties) {
    $serverId = $prop.Name
    $server = $prop.Value
    if ($server.PSObject.Properties["env"]) {
      Write-Host "[FAIL] .cursor/mcp.json server '$serverId' has env block — move secrets to .cursor/mcp.local.json (gitignored)"
      $fail = $true
    }
  }
  if (-not $fail) {
    Write-Host "[OK]   baseline server ids: $($required -join ', ')"
    Write-Host "[OK]   committed baseline has no env blocks"
  }
}

Write-Host ""
Write-Host "External steps (not scriptable from repo):"
Write-Host "  - Cursor: enable MCP servers in UI; Linear OAuth if you use Linear."
Write-Host "  - GitHub PAT: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens"
Write-Host "  - Linear MCP: https://linear.app/docs/mcp"
Write-Host "  - Cursor MCP docs: https://cursor.com/docs"
Write-Host ""

if ($fail) {
  Write-Host "Result: FAIL"
  exit 1
}
if ($warn) {
  Write-Host "Result: OK with warnings"
  exit 0
}
Write-Host "Result: OK"
exit 0

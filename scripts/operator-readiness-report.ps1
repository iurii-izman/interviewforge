# Report-only operator workstation snapshot: LiteLLM liveliness + MCP repo precheck.
# No secrets printed. Does not install LiteLLM, Cursor, or providers.
# Optional: set LITELLM_BASE_URL (Process/User) to match app settings; else defaults to http://127.0.0.1:4000

$ErrorActionPreference = "Continue"
$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$litellm = [ordered]@{ ran = $true; exit_code = $null; json = $null }
$healthScript = Join-Path $repoRoot "scripts/litellm-health.ps1"
$rawHealth = & pwsh -NoLogo -NoProfile -File $healthScript 2>&1 | Out-String
$litellm.exit_code = $LASTEXITCODE
try {
  $litellm.json = ($rawHealth.Trim() | ConvertFrom-Json -Depth 6)
} catch {
  $litellm.json = @{ parse_error = $true }
}

$mcp = [ordered]@{ ran = $true; exit_code = $null }
$precheck = Join-Path $repoRoot "scripts/mcp-precheck.ps1"
$null = & pwsh -NoLogo -NoProfile -File $precheck 2>&1
$mcp.exit_code = $LASTEXITCODE

$sanity = [ordered]@{ ran = $true; exit_code = $null }
$sanityScript = Join-Path $repoRoot "scripts/mcp-local-config-sanity.ps1"
$null = & pwsh -NoLogo -NoProfile -File $sanityScript 2>&1
$sanity.exit_code = $LASTEXITCODE

$exampleConfig = Test-Path (Join-Path $repoRoot "config/litellm/litellm_config.example.yaml")

$overall = "unknown"
if ($mcp.exit_code -ne 0) {
  $overall = "mcp_baseline_failed"
} elseif ($sanity.exit_code -ne 0) {
  $overall = "mcp_local_json_invalid"
} elseif ($litellm.exit_code -ne 0) {
  $overall = "mcp_ok_proxy_not_running"
} else {
  $overall = "mcp_ok_proxy_reachable"
}

$report = [ordered]@{
  schema = "interviewforge.operator_readiness.v1"
  generated_at = (Get-Date).ToString("s")
  overall_status = $overall
  interpretation = "mcp_ok_* = committed MCP JSON + optional mcp.local.json are structurally fine; LiteLLM liveliness is separate — proxy_not_running is normal when the operator has not started LiteLLM on LITELLM_BASE_URL / :4000."
  litellm_proxy = [ordered]@{
    liveliness_exit_code = $litellm.exit_code
    liveliness = $litellm.json
    hint = "Match URL to app settings litellmBaseUrl (default http://127.0.0.1:4000). Set LITELLM_BASE_URL for this script if non-default."
  }
  mcp_repo_precheck = [ordered]@{
    exit_code = $mcp.exit_code
    ok = ($mcp.exit_code -eq 0)
  }
  mcp_local_sanity = [ordered]@{
    exit_code = $sanity.exit_code
    ok = ($sanity.exit_code -eq 0)
  }
  committed_operator_artifacts = [ordered]@{
    litellm_example_yaml = $exampleConfig
  }
  human_only_actions = @(
    "Install and start LiteLLM (or Docker) on your machine; copy config from config/litellm/litellm_config.example.yaml — see docs/local-models.md.",
    "Export upstream API keys in the shell that starts LiteLLM (e.g. ANTHROPIC_API_KEY); never commit them.",
    "In the app: set litellm base URL and model aliases; store proxy bearer in Windows Credential Manager if master_key is enabled.",
    "Cursor MCP: create PATs/OAuth, merge .cursor/mcp.local.json, choose allowlisted paths — see docs/mcp-setup.md.",
    "Prove chat path: pwsh -File scripts/litellm-chat.ps1 -Model <alias> (requires proxy up + keying)."
  )
  doc_links = @(
    "docs/local-models.md",
    "docs/llm-routing.md",
    "docs/mcp-setup.md",
    "config/litellm/README.md"
  )
}

$report | ConvertTo-Json -Depth 12
exit 0

# Runs per-file Promptfoo configs (echo = prompt text). Domain yaml set must mirror prompts/*.md
# (enforced by scripts/check-prompt-domain-coverage.ps1).
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$coverage = Join-Path $PSScriptRoot "check-prompt-domain-coverage.ps1"
& pwsh -NoLogo -NoProfile -File $coverage
if ($LASTEXITCODE -ne 0) {
  exit $LASTEXITCODE
}

$configs = @(
  Get-ChildItem -LiteralPath $repoRoot -Filter "promptfooconfig.domain-*.yaml" -File |
    Sort-Object Name |
    ForEach-Object { $_.Name }
)

foreach ($c in $configs) {
  pnpm exec promptfoo eval -c $c
  if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
  }
}

# Runs per-file Promptfoo configs (echo = prompt text); keep list in sync with prompts/*.md coverage.
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$configs = @(
  "promptfooconfig.domain-behavioral.yaml",
  "promptfooconfig.domain-technical-crm.yaml",
  "promptfooconfig.domain-coding.yaml",
  "promptfooconfig.domain-case-study.yaml",
  "promptfooconfig.domain-practice.yaml",
  "promptfooconfig.domain-review.yaml",
  "promptfooconfig.domain-hint.yaml",
  "promptfooconfig.domain-classifier.yaml"
)

foreach ($c in $configs) {
  pnpm exec promptfoo eval -c $c
  if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
  }
}

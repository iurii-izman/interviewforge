# Fail-fast: every prompts/*.md must have exactly one matching promptfooconfig.domain-<stem>.yaml
# and there must be no orphan domain-* yaml without a corresponding markdown file.
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$promptsDir = Join-Path $repoRoot "prompts"

$md = @(Get-ChildItem -LiteralPath $promptsDir -Filter "*.md" -File | Sort-Object Name)
$expected = @(
  $md | ForEach-Object { "promptfooconfig.domain-$($_.BaseName).yaml" }
)

$actual = @(
  Get-ChildItem -LiteralPath $repoRoot -Filter "promptfooconfig.domain-*.yaml" -File | Sort-Object Name | ForEach-Object { $_.Name }
)

$diff = Compare-Object -ReferenceObject $expected -DifferenceObject $actual
if ($diff) {
  foreach ($row in $diff) {
    if ($row.SideIndicator -eq "<=") {
      Write-Host "FAIL missing Promptfoo config for prompts markdown: expected file $($row.InputObject)"
    } else {
      Write-Host "FAIL orphan domain config (no matching prompts/<stem>.md): $($row.InputObject)"
    }
  }
  exit 1
}

Write-Host "OK domain coverage: $($expected.Count) prompts/*.md <-> $($actual.Count) promptfooconfig.domain-*.yaml"
exit 0

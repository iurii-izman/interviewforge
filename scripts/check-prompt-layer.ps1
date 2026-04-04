# Deterministic prompt-layer gate: files exist, no placeholder wording, minimum substance.
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$promptsDir = Join-Path $repoRoot "prompts"

$checks = @(
  @{
    Name    = "hint.md"
    MinLen  = 200
    Needles = @("[TYPE]", "[ANSWER]", "[ADVICE]", "parseHintOutput")
  },
  @{
    Name    = "classifier.md"
    MinLen  = 200
    Needles = @("QUESTION", "NOT", "Current line")
  },
  @{
    Name    = "behavioral.md"
    MinLen  = 400
    Needles = @("поведен", "STAR", "hint.md")
  },
  @{
    Name    = "technical-crm.md"
    MinLen  = 400
    Needles = @("CRM", "интеграц", "hint.md")
  },
  @{
    Name    = "coding.md"
    MinLen  = 400
    Needles = @("код", "hint.md", "O(")
  },
  @{
    Name    = "case-study.md"
    MinLen  = 400
    Needles = @("кейс", "hint.md", "допущен")
  },
  @{
    Name    = "practice.md"
    MinLen  = 200
    Needles = @("Практика", "llm_run_hint", "hint.md")
  },
  @{
    Name    = "review.md"
    MinLen  = 200
    Needles = @("Разбор", "review_markdown", "SQLite")
  }
)

$failed = $false

foreach ($c in $checks) {
  $path = Join-Path $promptsDir $c.Name
  if (-not (Test-Path -LiteralPath $path)) {
    Write-Host "FAIL missing file: $($c.Name)"
    $failed = $true
    continue
  }
  $text = Get-Content -LiteralPath $path -Raw -Encoding utf8
  if ($text.Length -lt $c.MinLen) {
    Write-Host "FAIL too short ($($text.Length) < $($c.MinLen)): $($c.Name)"
    $failed = $true
  }
  if ($text -match "(?i)placeholder") {
    Write-Host "FAIL contains 'placeholder': $($c.Name)"
    $failed = $true
  }
  foreach ($n in $c.Needles) {
    if ($text -notlike "*$n*") {
      Write-Host "FAIL missing marker '$n' in $($c.Name)"
      $failed = $true
    }
  }
}

if ($failed) {
  exit 1
}

Write-Host "OK prompt layer checks passed for $($checks.Count) files."

param(
  [string]$BaseUrl = "http://127.0.0.1:4000"
)

function Invoke-JsonScript {
  param(
    [string]$Command,
    [string]$WorkingDirectory = (Get-Location).Path
  )

  $output = & pwsh -NoLogo -NoProfile -Command $Command 2>&1
  if ($LASTEXITCODE -ne 0 -and -not $output) {
    return [ordered]@{
      ok = $false
      error = "command_failed"
      raw = $null
    }
  }

  $text = ($output | Out-String).Trim()
  try {
    return $text | ConvertFrom-Json -Depth 10
  } catch {
    return [ordered]@{
      ok = $false
      error = "invalid_json"
      raw = $text
    }
  }
}

function Test-LiteLLMModel {
  param(
    [string]$Model,
    [string]$BaseUrl
  )

  $uri = [System.Uri]::new($BaseUrl.TrimEnd("/") + "/v1/chat/completions")
  $body = @{
    model = $Model
    messages = @(
      @{
        role = "user"
        content = "Reply with only OK"
      }
    )
  } | ConvertTo-Json -Depth 6

  try {
    $response = Invoke-RestMethod -Uri $uri -Method Post -ContentType "application/json" -Body $body -TimeoutSec 30
    return [ordered]@{
      ok = $true
      model = $Model
      returned_model = $response.model
      assistant_text = if ($response.choices -and $response.choices.Count -gt 0) { $response.choices[0].message.content } else { $null }
    }
  } catch {
    $statusCode = $null
    if ($_.Exception.PSObject.Properties["Response"] -and $_.Exception.Response -and $_.Exception.Response.StatusCode) {
      $statusCode = [int]$_.Exception.Response.StatusCode
    }
    return [ordered]@{
      ok = $false
      model = $Model
      status_code = $statusCode
      error = $_.Exception.Message
    }
  }
}

$preflight = & pwsh -NoLogo -NoProfile -File (Join-Path $PSScriptRoot "runtime-preflight.ps1") -BaseUrl $BaseUrl |
  Out-String |
  ConvertFrom-Json -Depth 10

$dbJson = @'
import json
import os
import sqlite3

report = {
    "database": {
        "path": os.path.expandvars(r"%LOCALAPPDATA%\\com.interviewforge.app\\interviewforge.db"),
        "exists": False,
        "counts": {},
        "latest_session": None,
        "latest_detected_questions": [],
        "latest_ai_responses": [],
        "latest_cost_events": [],
        "fast_hint_proven": False,
        "deep_think_proven": False,
    },
    "credentials": {
        "deepgram_api_key": None,
        "litellm_api_key": None,
        "backend": None,
    },
}

db_path = report["database"]["path"]
if os.path.exists(db_path):
    report["database"]["exists"] = True
    conn = sqlite3.connect(db_path)
    cur = conn.cursor()

    for table in [
        "profile",
        "session",
        "story_card",
        "cheatsheet",
        "detected_question",
        "ai_response",
        "cost_event",
        "transcript_chunk",
    ]:
        report["database"]["counts"][table] = cur.execute(f"SELECT COUNT(*) FROM {table}").fetchone()[0]

    session_row = cur.execute(
        "SELECT id, status, started_at, ended_at FROM session ORDER BY started_at DESC LIMIT 1"
    ).fetchone()
    if session_row:
        report["database"]["latest_session"] = {
            "id": session_row[0],
            "status": session_row[1],
            "started_at": session_row[2],
            "ended_at": session_row[3],
        }

    for row in cur.execute(
        "SELECT id, session_id, normalized_text, question_type, detection_stage, confidence, created_at "
        "FROM detected_question ORDER BY created_at DESC LIMIT 5"
    ):
        report["database"]["latest_detected_questions"].append(
            {
                "id": row[0],
                "session_id": row[1],
                "normalized_text": row[2],
                "question_type": row[3],
                "detection_stage": row[4],
                "confidence": row[5],
                "created_at": row[6],
            }
        )

    for row in cur.execute(
        "SELECT id, detected_question_id, provider, model, is_deep_think, estimated_cost_usd, created_at "
        "FROM ai_response ORDER BY created_at DESC LIMIT 10"
    ):
        report["database"]["latest_ai_responses"].append(
            {
                "id": row[0],
                "detected_question_id": row[1],
                "provider": row[2],
                "model": row[3],
                "is_deep_think": bool(row[4]),
                "estimated_cost_usd": row[5],
                "created_at": row[6],
            }
        )

    for row in cur.execute(
        "SELECT id, session_id, provider, model, event_type, amount_usd, created_at "
        "FROM cost_event ORDER BY created_at DESC LIMIT 10"
    ):
        report["database"]["latest_cost_events"].append(
            {
                "id": row[0],
                "session_id": row[1],
                "provider": row[2],
                "model": row[3],
                "event_type": row[4],
                "amount_usd": row[5],
                "created_at": row[6],
            }
        )

    report["database"]["fast_hint_proven"] = any(
        (not row["is_deep_think"]) for row in report["database"]["latest_ai_responses"]
    )
    report["database"]["deep_think_proven"] = any(
        row["is_deep_think"] for row in report["database"]["latest_ai_responses"]
    )

    conn.close()

try:
    import keyring

    kr = keyring.get_keyring()
    report["credentials"]["backend"] = f"{type(kr).__module__}.{type(kr).__name__}"
    for account in ["deepgram_api_key", "litellm_api_key"]:
        value = keyring.get_password("com.interviewforge.app.credentials", account)
        report["credentials"][account] = bool(value)
except Exception as exc:
    report["credentials"]["backend"] = f"unavailable: {exc}"

print(json.dumps(report))
'@

$dbReportText = $dbJson | & python -
$dbReport = $dbReportText | ConvertFrom-Json -Depth 10

$modelChecks = [ordered]@{
  fast_hint_model = Test-LiteLLMModel -Model "claude-haiku-4-5-20251001" -BaseUrl $BaseUrl
  deep_think_model = Test-LiteLLMModel -Model "claude-sonnet-4-6-20250514" -BaseUrl $BaseUrl
}

$b02Done =
  $preflight.proxy.status -eq "ok" -and
  $preflight.settings.status -eq "loaded" -and
  $modelChecks.fast_hint_model.ok -and
  $modelChecks.deep_think_model.ok -and
  $dbReport.database.fast_hint_proven -and
  $dbReport.database.deep_think_proven

$report = [ordered]@{
  generated_at = (Get-Date).ToString("s")
  b02_minimum_done = $b02Done
  notes = @(
    "B02 is considered done when settings are loaded, LiteLLM health is green, both app model aliases answer through the proxy, and both fast hint + deep think are present in SQLite.",
    "Deepgram remains optional for B02 and should be validated separately."
  )
  preflight = $preflight
  model_checks = $modelChecks
  runtime_state = $dbReport
}

$report | ConvertTo-Json -Depth 10

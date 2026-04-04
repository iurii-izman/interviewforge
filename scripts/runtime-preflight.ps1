param(
  [string]$BaseUrl = "http://127.0.0.1:4000"
)

function Get-CommandReport {
  param([string]$Name)

  $cmd = Get-Command $Name -ErrorAction SilentlyContinue
  if ($cmd) {
    return [ordered]@{
      present = $true
      path = $cmd.Source
    }
  }

  return [ordered]@{
    present = $false
    path = $null
  }
}

function Get-EnvPresence {
  param([string]$Name)

  $processValue = [System.Environment]::GetEnvironmentVariable($Name, "Process")
  $userValue = [System.Environment]::GetEnvironmentVariable($Name, "User")
  $machineValue = [System.Environment]::GetEnvironmentVariable($Name, "Machine")

  return [ordered]@{
    process = -not [string]::IsNullOrWhiteSpace($processValue)
    user = -not [string]::IsNullOrWhiteSpace($userValue)
    machine = -not [string]::IsNullOrWhiteSpace($machineValue)
    any = (
      -not [string]::IsNullOrWhiteSpace($processValue) -or
      -not [string]::IsNullOrWhiteSpace($userValue) -or
      -not [string]::IsNullOrWhiteSpace($machineValue)
    )
  }
}

function Read-SettingsSummary {
  param([string]$Path)

  if (-not (Test-Path -LiteralPath $Path)) {
    return [ordered]@{
      status = "missing"
      path = $Path
    }
  }

  try {
    $raw = Get-Content -LiteralPath $Path -Raw -Encoding utf8
    $json = $raw | ConvertFrom-Json
    return [ordered]@{
      status = "loaded"
      path = $Path
      schema_version = $json.schemaVersion
      litellm_base_url = $json.litellmBaseUrl
      default_hint_model = $json.defaultHintModel
      default_classifier_model = $json.defaultClassifierModel
      default_deep_think_model = $json.defaultDeepThinkModel
      primary_language = $json.primaryLanguage
    }
  } catch {
    return [ordered]@{
      status = "invalid_json"
      path = $Path
      error = $_.Exception.Message
    }
  }
}

$settingsPath = Join-Path $env:APPDATA "com.interviewforge.app\settings.json"
$dbPath = Join-Path $env:LOCALAPPDATA "com.interviewforge.app\interviewforge.db"

$proxyHealth = [ordered]@{
  status = "unreachable"
  url = $BaseUrl.TrimEnd("/") + "/health/liveliness"
}

try {
  $resp = Invoke-WebRequest -Uri $proxyHealth.url -UseBasicParsing -TimeoutSec 5
  $proxyHealth.status = "ok"
  $proxyHealth.status_code = [int]$resp.StatusCode
} catch {
  $proxyHealth.error = $_.Exception.Message
  if ($_.Exception.PSObject.Properties["Response"] -and $_.Exception.Response -and $_.Exception.Response.StatusCode) {
    $proxyHealth.status_code = [int]$_.Exception.Response.StatusCode
  }
}

$report = [ordered]@{
  generated_at = (Get-Date).ToString("s")
  base_url = $BaseUrl
  commands = [ordered]@{
    python = Get-CommandReport "python"
    pip = Get-CommandReport "pip"
    pnpm = Get-CommandReport "pnpm"
    cargo = Get-CommandReport "cargo"
    litellm = Get-CommandReport "litellm"
  }
  tauri_cli = [ordered]@{
    repo_script_available = $true
    note = "Use 'pnpm tauri --version' or 'pnpm tauri dev' from repo root."
  }
  env = [ordered]@{
    anthropic_api_key = Get-EnvPresence "ANTHROPIC_API_KEY"
    openai_api_key = Get-EnvPresence "OPENAI_API_KEY"
    deepgram_api_key = Get-EnvPresence "DEEPGRAM_API_KEY"
    litellm_master_key = Get-EnvPresence "LITELLM_MASTER_KEY"
  }
  app_paths = [ordered]@{
    settings_path = $settingsPath
    settings_exists = Test-Path -LiteralPath $settingsPath
    database_path = $dbPath
    database_exists = Test-Path -LiteralPath $dbPath
  }
  settings = Read-SettingsSummary -Path $settingsPath
  proxy = $proxyHealth
}

$report | ConvertTo-Json -Depth 8

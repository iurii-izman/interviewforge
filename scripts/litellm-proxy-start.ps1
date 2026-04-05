param(
  [string]$ConfigPath = "config/litellm/litellm_config.example.yaml",
  [int]$Port = 4000,
  [string]$Host = "127.0.0.1",
  [switch]$Debug
)

$resolvedConfig = Resolve-Path -LiteralPath $ConfigPath -ErrorAction Stop

$env:PYTHONIOENCODING = "utf-8"
$env:PYTHONUTF8 = "1"

$args = @(
  "--config", $resolvedConfig.Path,
  "--host", $Host,
  "--port", "$Port"
)

if ($Debug) {
  $args += "--debug"
}

Write-Host "Starting LiteLLM proxy with UTF-8 console settings..."
Write-Host "Config: $($resolvedConfig.Path)"
Write-Host "Listen: http://$Host`:$Port"

& litellm @args

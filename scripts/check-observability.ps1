$varsToCheck = @(
  "LANGFUSE_PUBLIC_KEY",
  "LANGFUSE_SECRET_KEY",
  "LANGFUSE_BASE_URL",
  "SENTRY_DSN",
  "SENTRY_AUTH_TOKEN",
  "SENTRY_ORG",
  "SENTRY_PROJECT"
)

foreach ($name in $varsToCheck) {
  $value = [System.Environment]::GetEnvironmentVariable($name, "User")
  if ([string]::IsNullOrWhiteSpace($value)) {
    Write-Host "$name=MISSING"
  } else {
    Write-Host "$name=SET"
  }
}

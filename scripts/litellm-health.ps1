param(
  [string]$BaseUrl = "http://127.0.0.1:4000",
  [int]$TimeoutSec = 5
)

$uri = [System.Uri]::new($BaseUrl.TrimEnd("/") + "/health/liveliness")

try {
  $response = Invoke-WebRequest -Uri $uri -UseBasicParsing -TimeoutSec $TimeoutSec
  $result = [ordered]@{
    ok = $true
    base_url = $BaseUrl
    url = $uri.AbsoluteUri
    status_code = [int]$response.StatusCode
  }
  $result | ConvertTo-Json -Depth 4
  exit 0
} catch {
  $statusCode = $null
  if ($_.Exception.PSObject.Properties["Response"] -and $_.Exception.Response -and $_.Exception.Response.StatusCode) {
    $statusCode = [int]$_.Exception.Response.StatusCode
  }
  $result = [ordered]@{
    ok = $false
    base_url = $BaseUrl
    url = $uri.AbsoluteUri
    status_code = $statusCode
    error = $_.Exception.Message
  }
  $result | ConvertTo-Json -Depth 4
  exit 1
}

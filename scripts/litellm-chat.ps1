param(
  [Parameter(Mandatory = $true)]
  [string]$Model,
  [string]$Prompt = "Reply with only OK",
  [string]$BaseUrl = "http://127.0.0.1:4000",
  [string]$ApiKey = "",
  [int]$TimeoutSec = 30
)

$uri = [System.Uri]::new($BaseUrl.TrimEnd("/") + "/v1/chat/completions")
$headers = @{}
if (-not [string]::IsNullOrWhiteSpace($ApiKey)) {
  $headers["Authorization"] = "Bearer $ApiKey"
}

$body = @{
  model = $Model
  messages = @(
    @{
      role = "user"
      content = $Prompt
    }
  )
} | ConvertTo-Json -Depth 6

try {
  $response = Invoke-RestMethod `
    -Uri $uri `
    -Method Post `
    -ContentType "application/json" `
    -Headers $headers `
    -Body $body `
    -TimeoutSec $TimeoutSec

  $assistantText = $null
  if ($response.choices -and $response.choices.Count -gt 0) {
    $assistantText = $response.choices[0].message.content
  }

  $result = [ordered]@{
    ok = $true
    base_url = $BaseUrl
    model = $response.model
    id = $response.id
    assistant_text = $assistantText
    usage = $response.usage
  }
  $result | ConvertTo-Json -Depth 8
  exit 0
} catch {
  $statusCode = $null
  $responseBody = $null

  if ($_.Exception.PSObject.Properties["Response"] -and $_.Exception.Response) {
    try {
      $statusCode = [int]$_.Exception.Response.StatusCode
    } catch {
    }
  }

  $result = [ordered]@{
    ok = $false
    base_url = $BaseUrl
    model = $Model
    status_code = $statusCode
    error = $_.Exception.Message
    response_body = $responseBody
  }
  $result | ConvertTo-Json -Depth 8
  exit 1
}

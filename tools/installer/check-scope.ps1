# Fails when the Windows installer still mentions a cut feature (torrents, magnet links,
# MCP) or loses the browser integration, startup task or native-messaging host registration.
$ErrorActionPreference = "Stop"
$dir = $PSScriptRoot
$problems = @()
$removed = '(?i)torrent|magnet|dwndo-mcp'
foreach ($name in "mdm.iss", "build.ps1") {
  $path = Join-Path $dir $name
  $lines = Get-Content -LiteralPath $path
  # Lines between "check-scope: allow-begin" and "allow-end" may name a cut feature: they clean
  # up what a v0.1 install left behind (its associations and MCP binary), which is the point.
  $allowed = $false
  for ($i = 0; $i -lt $lines.Count; $i++) {
    if ($lines[$i] -match 'check-scope: allow-begin') { $allowed = $true; continue }
    if ($lines[$i] -match 'check-scope: allow-end') { $allowed = $false; continue }
    if (-not $allowed -and $lines[$i] -match $removed) {
      $problems += "${name}:$($i + 1): removed-scope token '$($Matches[0])': $($lines[$i].Trim())"
    }
  }
}
$iss = Get-Content -LiteralPath (Join-Path $dir "mdm.iss") -Raw
foreach ($needle in 'Name: "browser"', 'Name: "startup"') {
  if (-not $iss.Contains($needle)) {
    $problems += "mdm.iss: missing required task $needle"
  }
}
if (-not $iss.Contains('#define HostExe "dwndo-nmhost.exe"')) {
  $problems += "mdm.iss: missing native-messaging host (#define HostExe)"
}
if (-not $iss.Contains('Filename: "{app}\{#HostExe}"; Parameters: "--register"')) {
  $problems += "mdm.iss: missing native-messaging host registration (--register)"
}
if ($problems.Count -gt 0) {
  foreach ($p in $problems) {
    [Console]::Error.WriteLine("check-scope: $p")
  }
  exit 1
}
Write-Output "check-scope: installer scope OK"

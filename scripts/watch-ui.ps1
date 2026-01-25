Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

Write-Host "==> watch (frontend build)"
Push-Location (Join-Path $RootDir "frontend")
try {
  npm install --no-audit --no-fund
  npm run build -- --watch
} finally {
  Pop-Location
}


Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

Write-Host "==> format (frontend)"
Push-Location (Join-Path $RootDir "frontend")
try {
  npm install --no-audit --no-fund
  npm run format

  Write-Host "==> static checks (frontend)"
  npm run typecheck
  npm run lint

  Write-Host "==> tests (frontend)"
  npm test
} finally {
  Pop-Location
}

Write-Host "==> format (backend)"
Push-Location $RootDir
try {
  cargo fmt

  Write-Host "==> static checks (backend)"
  cargo clippy --all-targets -- -D warnings

  Write-Host "==> tests (backend)"
  cargo test
} finally {
  Pop-Location
}


Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

Write-Host "==> build (frontend)"
Push-Location (Join-Path $RootDir "frontend")
try {
  npm install --no-audit --no-fund
  npm run build
} finally {
  Pop-Location
}

Write-Host "==> build (backend, release, embeds frontend/dist)"
Push-Location $RootDir
try {
  cargo build --release
} finally {
  Pop-Location
}

Write-Host "==> done"
Write-Host ("binary: " + (Join-Path $RootDir "target/release/self_contained_rust_app"))


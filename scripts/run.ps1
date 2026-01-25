Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

param(
  [ValidateSet("dev", "embedded")]
  [string] $Mode = "dev"
)

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

switch ($Mode) {
  "dev" {
    $env:STATIC_MODE = "fs"
    if (-not $env:STATIC_DIR) { $env:STATIC_DIR = "frontend/dist" }
  }
  "embedded" {
    Remove-Item Env:STATIC_MODE -ErrorAction SilentlyContinue
    Remove-Item Env:STATIC_DIR -ErrorAction SilentlyContinue
  }
}

if (-not $env:HOST) { $env:HOST = "0.0.0.0" }
if (-not $env:PORT) { $env:PORT = "8080" }
if (-not $env:RUST_LOG) { $env:RUST_LOG = "info" }

Write-Host "==> run (backend) mode=$Mode"
Push-Location $RootDir
try {
  cargo run
} finally {
  Pop-Location
}


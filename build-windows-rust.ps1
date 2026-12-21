$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Rust is not installed. Install it from https://rustup.rs first." -ForegroundColor Red
    exit 1
}

try {
    cargo tauri --version | Out-Null
} catch {
    Write-Host "Installing Tauri v2 CLI..." -ForegroundColor Cyan
    cargo install tauri-cli --version "^2" --locked
}

Write-Host "Building ultra-efficient Rust NSIS Windows Installer (.exe)..." -ForegroundColor Cyan
cargo tauri build --bundles nsis

$bundleDir = ".\src-tauri\target\release\bundle\nsis"
Write-Host "Done! Find your installer in $bundleDir" -ForegroundColor Green
if (Test-Path $bundleDir) {
    Invoke-Item $bundleDir
}

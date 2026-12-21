@echo off
echo Checking Rust toolchain...
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Download rustup from https://rustup.rs and re-run this script.
  pause
  exit /b 1
)
echo Installing Tauri v2 CLI if missing...
cargo tauri --version >nul 2>nul
if errorlevel 1 (
  cargo install tauri-cli --version "^2" --locked
  if errorlevel 1 (
    echo Failed to install tauri-cli.
    pause
    exit /b 1
  )
)
echo Building ultra-efficient Rust NSIS Windows Installer (.exe)...
cargo tauri build --bundles nsis
if errorlevel 1 (
  echo Build failed.
  pause
  exit /b 1
)
echo.
echo Done! Your installer is ready inside: src-tauri\target\release\bundle\nsis\
explorer src-tauri\target\release\bundle\nsis
pause

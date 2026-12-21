# Sightline — Windows 10 & 11 Native Rust Desktop App (Tauri v2)

Ultra-efficient native Windows 10 & 11 `.exe` wrapper built with **Rust** and **Tauri v2** using the OS-native **WebView2** engine instead of bundling Chromium.

## Why Rust / Tauri v2?
- Tiny NSIS `.exe` installer (~3–6 MB instead of ~120 MB Electron)
- Much lower memory usage (~40–70 MB idle)
- Link-time optimized, stripped native binary (`opt-level = "s"`, `lto = true`, `panic = "abort"`)

## Build via GitHub Actions (No Local Tools Needed)
1. Unzip this package into your GitHub repo root (so `.github/workflows/build-windows-rust-exe.yml` is inside `.github/workflows/`).
2. Push to GitHub or trigger **Actions → Build Windows 10 & 11 Rust EXE**.
3. Download your `.exe` installer under **Actions → Artifacts → Sightline-Rust-Windows-Installer**.

No `GH_TOKEN` is required.

## Build Locally on Windows 10/11
Requires Rust (`https://rustup.rs`) and Microsoft C++ Build Tools (usually pre-installed with Visual Studio Build Tools).
Double-click `build-windows-rust.bat` (or run `.\build-windows-rust.ps1` in PowerShell).

## Configure Server URL
By default, Sightline opens `http://localhost:3000`. Point it at your deployed Sightline web URL with:

```powershell
$env:SIGHTLINE_APP_URL="https://your-sightline-deployment.example.com"
.\Sightline.exe
```

## Native Windows Features
- System tray icon with Show / Toggle Click-Through / Quit menu
- Global mute hotkey: `Ctrl+Shift+Space`
- Always-on-top click-through overlay hotkey: `Ctrl+Shift+O`
- Safe `http://` and `https://` URL validation before launching

# QuickSnap

A tiny, **zero-dependency pure Rust + Win32** Windows screenshot utility (~260 KB standalone `.exe`, **~1.6 MB private RAM**, ~9.7 MB working set — no `.NET`, no Electron, no WebView2, no external crates).

## Features
- **Press `PrtSc`** to open a rounded dark floating capture bar:
  - **Toàn màn hình** (Full screen — hotkey `1`)
  - **Khu vực** (Flicker-free frozen overlay with drag-select & live `W × H` badge — hotkey `2` / `Enter`)
  - **`✕`** (Cancel — hotkey `Esc` or right-click)
- **Press `Shift + PrtSc`** to **instant-capture full screen** without opening the bar.
- Borderless real-time **liquid-glass water-ripple refraction shader** after every capture (pure Rust CPU bilinear pixel displacement + subtle optical dispersion & specular crest sheen, ~60 FPS, zero external crates).
- **DPI-aware** and **multi-monitor** virtual screen support.
- Automatically **copies to Clipboard** and **saves PNG** (via native `gdiplus.dll`) to `%TEMP%\Screenshots`.
- Runs quietly in the **system tray** with a custom icon and quick menu (capture, open temp folder, open Windows `PrtSc` settings, exit).
- Single-instance safe (`CreateMutexW`).

## Performance (v2.0.0 Rust vs v1.0.0 C#)
| Version | Stack | Private RAM | Working Set | Binary Size |
| :--- | :--- | ---: | ---: | ---: |
| **v2.0.0 (Current)** | **Pure Rust + Win32 (0 crates)** | **~1.6 MB** | **~9.7 MB** | 260 KB |
| v1.0.0 (Legacy) | C# + .NET Framework WinForms | — | ~30.1 MB | 17 KB |

## Build (Rust)
```powershell
cargo build --release
```
Output: `target\release\QuickSnap.exe` (dynamically loads `dwmapi.dll` and `gdiplus.dll`, so it compiles cleanly with `stable-x86_64-pc-windows-gnu` without extra import libraries).

*(Legacy C# source `QuickSnap.cs` and `build.ps1` are kept in the repo for zero-install builds using Windows' built-in `csc.exe`.)*

## Usage
1. Download `QuickSnap.exe` from [Releases](../../releases) (or build from source).
2. If pressing `PrtSc` still opens Windows Snipping Tool:
   - Open **Settings → Accessibility → Keyboard**
   - Turn off **Use the Print screen key to open screen capture**
   - Right-click the QuickSnap tray icon → **Thoát**, then reopen `QuickSnap.exe`.
3. Press `PrtSc` anywhere to capture.

## Auto-start with Windows (optional)
```powershell
Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'QuickSnap' -Value '"C:\path\to\QuickSnap.exe"'
```

## License
MIT

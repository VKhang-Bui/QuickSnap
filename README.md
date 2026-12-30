# QuickSnap

A tiny, zero-dependency Windows screenshot utility built with C# WinForms & Win32 API (~17 KB standalone `.exe`, no Electron, no WebView2).

## Features
- **Press `PrtSc`** to open a floating capture bar:
  - **Toàn màn hình** (Full screen — hotkey `1`)
  - **Khu vực** (Region drag-select overlay with live `W × H` pixel badge — hotkey `2` / `Enter`)
  - **`✕`** (Cancel — hotkey `Esc` or right-click)
- **DPI-aware** and **multi-monitor** virtual screen support.
- Automatically **copies to Clipboard** and **saves PNG** to `%TEMP%\Screenshots`.
- Runs quietly in the **system tray** with quick actions (capture, open temp folder, open Windows `PrtSc` settings, exit).
- Single-instance safe (`Mutex`).

## Build
No SDK installation required — uses the `.NET Framework csc.exe` built into Windows:

```powershell
.\build.ps1
```

This compiles `QuickSnap.cs` into a standalone `QuickSnap.exe` (~17 KB).

## Usage
1. Run `QuickSnap.exe` (you can also download it from [Releases](../../releases)).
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

# QuickSnap

> Ultra-lightweight, zero-dependency Windows screenshot utility written in **pure Rust + native Win32 API** — **0 external crates**, **285 KB** standalone `.exe`, **~1.6–2.2 MB private RAM**, **no `.NET`, no Electron, no WebView2**.

<p align="left">
  <img src="https://img.shields.io/badge/Rust-0%20crates-orange?logo=rust" alt="Rust 0 crates" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6?logo=windows" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Binary-285%20KB-2ea44f" alt="Binary 285 KB" />
  <img src="https://img.shields.io/badge/Private%20RAM-~1.6--2.2%20MB-38bdf8" alt="Private RAM" />
  <img src="https://img.shields.io/badge/Release-v2.4.0-6366f1" alt="Release v2.4.0" />
  <img src="https://img.shields.io/badge/License-MIT-lightgrey" alt="License MIT" />
</p>

---

## Highlights

- **Unified dimmed `PrtSc` overlay:** Freezes and darkens the screen with a rounded dark floating bar (**Toàn màn hình** | **Khu vực** | **✕**), rendered through a flicker-free backbuffer.
- **Instant Region default:** When the `PrtSc` overlay is open, **click & drag anywhere** outside the bar to start a Region capture immediately — no extra mode click required, and **no wave effect** on Region captures.
- **Instant Full-Screen (`Shift + PrtSc`):** Captures the monitor under your cursor immediately with a borderless, long-wavelength **60 FPS liquid-glass water ripple** (curves the actual captured screen pixels, zero borders or drawn rings).
- **Anti-spam hotkey queue flushing:** Rapidly mashing `PrtSc` / `Shift + PrtSc` drains queued `WM_HOTKEY` events via `PeekMessageW(..., PM_REMOVE)` and applies a `200 ms` cooldown so repeated presses never stack up.
- **Auto-copy & auto-save:** Copies every capture to the Clipboard (`CF_BITMAP`) and saves a timestamped PNG to `%TEMP%\Screenshots` via dynamically loaded `gdiplus.dll`.
- **DPI-aware & multi-monitor safe:** Handles mixed scaling and full virtual-screen coordinates cleanly.
- **Single-instance tray app:** Protected by `CreateMutexW`, lives silently in the system tray with quick actions.

---

## Controls & Shortcuts

| Action | Behavior |
| :--- | :--- |
| **`PrtSc`** *(or tray double-click)* | Freeze & dim screen with floating bar (**Toàn màn hình** \| **Khu vực** \| **✕**) |
| **Click & drag anywhere** *(overlay open)* | Immediately hide bar and start **Region** capture (no ripple) |
| **`Shift + PrtSc`** | Instant **Full-Screen** capture + liquid-glass water ripple |
| **`1`** *(overlay open)* | Capture **Full-Screen** + ripple |
| **`2`** / **`Enter`** *(overlay open)* | Hide bar and enter **Region** capture mode |
| **`Esc`** / **Right-click** | Cancel and close cleanly |

---

## Real-World Benchmarks

Measured directly on this test machine:
- **OS:** Microsoft Windows 11 Home (Build 26300)
- **CPU:** AMD Ryzen 7 8745H (8C / 16T)
- **RAM:** 16 GB (15.3 GB usable)
- **Display:** 1920×1080 @ 125% DPI

### Memory & Footprint Comparison

| Tool / Version | Stack | Idle Private RAM | Idle Working Set | Active / Capture Spike | Binary Size | External Deps |
| :--- | :--- | ---: | ---: | ---: | ---: | :--- |
| **QuickSnap v2.4.0** *(measured)* | **Pure Rust + Win32** | **`1.61–2.20 MB`** | **`10.8–16.7 MB`** | **`2.39 MB` Private** (`23.1 MB` WS) | **285 KB** | **0 crates** |
| QuickSnap v1.0.0 *(legacy, measured)* | C# + .NET WinForms | — | `29.0–30.1 MB` | — | 17 KB | `.NET Framework 4.x` |
| **Windows 11 Snipping Tool** *(measured)* | WinUI 3 / XAML | `0 MB` *(closed)* | `0 MB` *(closed)* | **`391.7 MB`** (`184.9 + 206.8 MB`) | System app | Windows App SDK |
| **WinShotX** *(published)* | Rust + Tauri 2 | — | `~33 MB` | — | — | WebView2 |
| **ShareX** *(typical)* | C# + .NET | — | `~50–120 MB` | — | — | `.NET` runtime *(full suite)* |

> **Honest notes:**
> - Rows marked *(measured)* were recorded directly on the test machine above (4 threads / ~200 handles idle for QuickSnap v2.4.0). *WinShotX* (`~33 MB`) and *ShareX* (`~50–120 MB`) are published/typical reference ranges—ShareX is a much larger all-in-one suite (video/GIF recording, OCR, uploaders, workflows).
> - Windows 11 Snipping Tool uses **`0 MB` RAM when closed** because `explorer.exe` natively intercepts `PrtSc` on demand. QuickSnap stays resident in the tray for **`~1.6–2.2 MB` Private RAM** so every capture avoids the **`~392 MB` WinUI launch spike**, saves directly to `%TEMP%\Screenshots`, copies to clipboard immediately, and blocks hotkey spam.

### Performance & Stress Tests

| Test | Measured Result |
| :--- | :--- |
| **Capture-to-PNG latency** (`Shift + PrtSc`) | **`~85–120 ms`** (including GDI+ PNG encode & clipboard copy) |
| **Liquid-glass water ripple** (20 frames, 1920×1080) | **`316 ms`** (**~15.8 ms/frame ≈ 60 FPS**) |
| **Anti-spam stress test** (10× `Shift + PrtSc`, 20 ms apart) | **Exactly `+1` PNG saved** (`0` queued repeats, `0` aftershocks) |
| **Overlay open & `Esc` dismiss** | Opens and destroys cleanly with no leaked memory |

### Ripple Optimization Progression

| Iteration | Approach | Ripple Duration |
| :--- | :--- | ---: |
| v2.3.0 draft | 3× float bilinear + per-pixel `sin`/`cos` + full-buffer copy | `1,594 ms` (~72 ms/frame) |
| v2.3.0 opt | 257-entry wave LUT + `std::thread::scope` + dirty-rect `BitBlt` | `583 ms` (~26 ms/frame) |
| **v2.4.0 (final)** | Single-thread **2×2 block** LUT + fixed-point bilinear + dirty-rect | **`316 ms` (~15.8 ms/frame ≈ 60 FPS)** — **5× faster** |

---

## Architecture (Why Zero Crates?)

- **Direct Win32 FFI:** Links only against built-in Windows system libraries (`kernel32`, `user32`, `gdi32`, `shell32`).
- **Dynamic `gdiplus.dll` loading:** Resolves GDI+ PNG encoder symbols at runtime via `LoadLibraryW` / `GetProcAddress`, so `stable-x86_64-pc-windows-gnu` compiles cleanly with **no MSVC Build Tools** and **no extra import `.lib` files**.
- **Flicker-free rendering:** Dedicated off-screen backbuffer (`back_dc`) for the dimmed overlay and floating bar; dirty-rect restore + `BitBlt` for the liquid-glass ripple loop.
- **Wave shader in pure CPU Rust:** Precomputed 257-entry raised-cosine single-wave LUT, 2×2 shared radial displacement vectors, and 8-bit fixed-point integer bilinear sampling for smooth curved refraction with subtle directional crest sheen.

---

## Quick Start

1. Download **`QuickSnap.exe`** from [Releases](../../releases/latest) (or build from source below).
2. *(Important)* Disable Windows' built-in `PrtSc` Snipping Tool binding so QuickSnap can own the key:
   - Open **Settings → Accessibility → Keyboard**
   - Turn off **Use the Print screen key to open screen capture**
   - If QuickSnap was already running, right-click its tray icon → **Thoát**, then reopen `QuickSnap.exe`.
3. Press **`PrtSc`** for the dimmed menu overlay, or **`Shift + PrtSc`** for instant full-screen capture.

### Auto-Start with Windows (Optional)

```powershell
Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'QuickSnap' -Value '"C:\path\to\QuickSnap.exe"'
```

---

## Build from Source

### Rust (v2.4.0 — recommended)

```powershell
cargo build --release
```

Output: `target\release\QuickSnap.exe` (**~285 KB**). Tested with `rustc 1.101.0` (`stable-x86_64-pc-windows-gnu`, minimal profile).

### Legacy C# (v1.0.0 — zero install, uses Windows' built-in `csc.exe`)

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

*(Kept in the repository as `QuickSnap.cs` for reference.)*

---

## License

[MIT](LICENSE) © 2026 [VKhang-Bui](https://github.com/VKhang-Bui)

# Limbus Terminal Stream

A Windows-native Rust application that captures Limbus Company (Unity) and streams it to your terminal at ~20-30 FPS with input forwarding.

## Features
- **DXGI Capture**: High-performance frame acquisition via Desktop Duplication.
- **Terminal Rendering**: 24-bit Truecolor block rendering using `▀`.
- **Diff-Based Updates**: Only redraws changed terminal cells to prevent flicker and minimize CPU usage.
- **Input Forwarding**: Forwards terminal keyboard and mouse input (left/right/middle click, scroll) to the Unity window using `SendInput`.
- **Self-Launching**: Auto-detects the game exe across common Steam install locations (or takes `--launch <path>`) and retries window discovery with a timeout instead of failing instantly. If it launched the game, closing the streamer (even via a crash or force-kill) closes the game with it, via a Windows job object — it never touches a game session it didn't start.
- **DPI Aware**: Handles coordinate mapping between terminal and window correctly on high-DPI displays.
- **Idle-Efficient**: The event loop blocks between frames instead of busy-polling, and the BGRA→RGB color swap happens once per downscaled terminal cell instead of once per source pixel — capturing a 1080p+ window no longer pegs a CPU core.

## Requirements
- **OS**: Windows 10/11 (64-bit).
- **Terminal**: A modern terminal with Truecolor support (Windows Terminal, Alacritty, or WezTerm recommended).
- **Permissions**: May require Administrator privileges to inject input into elevated windows.

## Usage
1. Just run the streamer — no need to open Limbus Company yourself:
   ```bash
   cargo run --release
   ```
   If the game isn't already running, it launches `LimbusCompany.exe` from the default Steam install path (`C:\Program Files (x86)\Steam\steamapps\common\Limbus Company\LimbusCompany.exe`, override with `--launch <path>`) and waits up to `--timeout` seconds (default 30) for its window to appear.
2. Press `Ctrl+F` to focus the window and start input capture.
3. Press `Ctrl+Q` to quit.

Plain `q`/`f` keypresses (and everything else) are forwarded to the game like any other key.

## Architecture
- `capture/`: DXGI and GDI frame acquisition.
- `render/`: Downscaling, double-buffering, and ANSI terminal output.
- `input/`: OS-level keyboard/mouse injection.
- `core/`: Config, state, and FPS tracking.

## Known Limitations
- **Minimized Windows**: Capture will freeze if the window is minimized.
- **Occlusion**: DXGI capture may show other windows if they overlap the game. (WGC implementation planned for Phase 2).

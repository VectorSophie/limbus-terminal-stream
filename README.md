# Limbus Terminal Stream

A Windows-native Rust application that captures Limbus Company (Unity) and streams it to your terminal at ~20-30 FPS with input forwarding.

## Features
- **DXGI Capture**: High-performance frame acquisition via Desktop Duplication.
- **Terminal Rendering**: 24-bit Truecolor block rendering using `▀`.
- **Diff-Based Updates**: Only redraws changed terminal cells to prevent flicker and minimize CPU usage.
- **Input Forwarding**: Forwards terminal keyboard input to the Unity window using `SendInput`.
- **DPI Aware**: Handles coordinate mapping between terminal and window correctly on high-DPI displays.

## Requirements
- **OS**: Windows 10/11 (64-bit).
- **Terminal**: A modern terminal with Truecolor support (Windows Terminal, Alacritty, or WezTerm recommended).
- **Permissions**: May require Administrator privileges to inject input into elevated windows.

## Usage
1. Run Limbus Company in Windowed mode.
2. Launch the streamer:
   ```bash
   cargo run --release -- --window-title "Limbus Company" --fps 30
   ```
3. Press `f` to focus the window and start input capture.
4. Press `q` to quit.

## Architecture
- `capture/`: DXGI and GDI frame acquisition.
- `render/`: Downscaling, double-buffering, and ANSI terminal output.
- `input/`: OS-level keyboard/mouse injection.
- `core/`: Config, state, and FPS tracking.

## Known Limitations
- **Minimized Windows**: Capture will freeze if the window is minimized.
- **Occlusion**: DXGI capture may show other windows if they overlap the game. (WGC implementation planned for Phase 2).

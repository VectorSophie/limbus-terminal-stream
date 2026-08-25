# Limbus Terminal Stream

A high-performance Windows-native streamer that captures **Limbus Company** (Unity) and renders it directly into your terminal using 24-bit Truecolor block characters.

## Features
- **Isolated Window Capture**: Uses **Windows Graphics Capture (WGC)** to stream the game surface directly, bypassing terminal overlays and preventing "hall of mirrors" recursion.
- **DPI-Aware Downscaling**: Optimized floating-point downscaling maps the entire 1080p+ game window to your specific terminal grid.
- **Zero-Allocation Hot Path**: Persistent pixel buffers eliminate heap churn for a stable 30 FPS experience.
- **Full Input Passthrough**:
    - **Keyboard**: Map terminal keys (Arrows, Space, Enter, etc.) directly to the game.
    - **Mouse**: Left/right/middle click and scroll, translated from terminal cell coordinates to game pixel coordinates.
- **Clean UI**: Automatically identifies Unity windows and ignores terminal shells.

## Installation & Setup

### Requirements
- **OS**: Windows 10 (Build 19041+) or Windows 11.
- **Terminal**: A GPU-accelerated terminal is **required** for high FPS.
    - Recommended: **Windows Terminal**, **Alacritty**, or **WezTerm**.
    - *Note: Classic CMD/PowerShell windows will lag due to slow ANSI rendering.*

### Running the Streamer
1. Open your modern terminal and navigate to the `deploy` folder.
2. Run the executable. It attaches to Limbus Company if it's already running, or launches it from the default Steam path otherwise:
   ```cmd
   limbus-terminal-stream.exe --fps 30
   :: non-default install location:
   limbus-terminal-stream.exe --launch "D:\SteamLibrary\steamapps\common\Limbus Company\LimbusCompany.exe"
   ```
3. **Controls**:
    - `Ctrl+F`: Focus the game window and begin input capture.
    - `Ctrl+Q`: Exit the streamer and restore terminal settings.
    - Plain `q`/`f` (and every other mapped key) go straight to the game.

## Technical Details
- **Backend**: Rust + `windows-rs` + `crossterm`.
- **Capture**: WGC (`IGraphicsCaptureItemInterop`) targeting `UnityWndClass`.
- **Rendering**: Optimized ANSI escape sequence grouping with double-buffering.

---
*Built for systems engineers who want to play Limbus Company in the most inappropriate places.*

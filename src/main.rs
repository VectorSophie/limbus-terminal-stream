use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyModifiers, MouseButton as CtMouseButton, MouseEventKind};
use std::path::Path;
use std::time::{Duration, Instant};

mod capture;
mod core;
mod input;
mod render;

use crate::capture::{
    window::{
        find_window_by_title, get_window_class_name, get_window_pid, get_window_title,
        wait_for_window,
    },
    CaptureBackend, DxgiBackend, GdiBackend, WgcBackend,
};
use crate::core::config::{BackendType, Config};
use crate::input::{keyboard::map_keycode, InputForwarder, MouseButton};
use crate::render::{downscale_into, DiffBuffer, TerminalRenderer};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "LimbusCompany")]
    window_title: String,

    #[arg(short, long, default_value_t = 30)]
    fps: u32,

    #[arg(short, long, value_enum, default_value = "wgc")]
    backend: BackendType,

    /// Path to LimbusCompany.exe to start if the window isn't already open.
    /// Auto-detected from common Steam install locations if not given.
    #[arg(short, long)]
    launch: Option<String>,

    /// How long to wait (seconds) for the game window to appear.
    #[arg(short, long, default_value_t = 30)]
    timeout: u64,
}

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

// ponytail: no registry lookup, just probe the install locations Steam actually uses.
// Covers 64-bit/32-bit Program Files and the common alternate-drive library layout.
const DEFAULT_LAUNCH_CANDIDATES: &[&str] = &[
    r"C:\Program Files (x86)\Steam\steamapps\common\Limbus Company\LimbusCompany.exe",
    r"C:\Program Files\Steam\steamapps\common\Limbus Company\LimbusCompany.exe",
    r"D:\SteamLibrary\steamapps\common\Limbus Company\LimbusCompany.exe",
    r"D:\Steam\steamapps\common\Limbus Company\LimbusCompany.exe",
    r"E:\SteamLibrary\steamapps\common\Limbus Company\LimbusCompany.exe",
    r"E:\Steam\steamapps\common\Limbus Company\LimbusCompany.exe",
];

fn find_default_launch_path() -> Option<String> {
    DEFAULT_LAUNCH_CANDIDATES
        .iter()
        .find(|p| Path::new(p).exists())
        .map(|p| p.to_string())
}

/// Ties the process behind `pid` to our own lifetime: if this process exits for
/// any reason (normal quit, panic, or being killed from outside), Windows tears
/// down the job object along with it, which force-kills every process assigned
/// to it. Only used for game instances we launched ourselves.
///
/// Note: we assign by the *window's* owning PID, found only after the window
/// actually appears — not the PID from `Command::spawn()`. Limbus's Steamworks
/// DRM relaunches itself through a second process, so the originally spawned
/// PID typically exits immediately and isn't the real game process.
fn kill_with_us(pid: u32) -> windows::core::Result<()> {
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, SetInformationJobObject,
        JobObjectExtendedLimitInformation, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE};

    unsafe {
        let job = CreateJobObjectW(None, None)?;

        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )?;

        let process = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, false, pid)?;
        AssignProcessToJobObject(job, process)?;
    }
    // `job` handle is intentionally leaked to our process for its whole lifetime —
    // that's what keeps the kill-on-close behavior armed until we exit.
    Ok(())
}

fn to_mouse_button(btn: CtMouseButton) -> MouseButton {
    match btn {
        CtMouseButton::Left => MouseButton::Left,
        CtMouseButton::Right => MouseButton::Right,
        CtMouseButton::Middle => MouseButton::Middle,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let args = Args::parse();

    let config = Config {
        fps: args.fps,
        backend: args.backend,
        window_title: args.window_title.clone(),
        ..Default::default()
    };

    println!("Searching for window: {}...", config.window_title);
    let mut we_launched_it = false;
    if find_window_by_title(&config.window_title).is_none() {
        let launch_path = args.launch.clone().or_else(find_default_launch_path);
        match launch_path {
            Some(path) => {
                println!("Not running yet, launching {}...", path);
                std::process::Command::new(&path).spawn()?;
                we_launched_it = true;
            }
            None => {
                return Err(concat!(
                    "Window not found and no LimbusCompany.exe located automatically. ",
                    "Pass --launch <path>."
                )
                .into());
            }
        }
    }

    let hwnd = wait_for_window(&config.window_title, Duration::from_secs(args.timeout))
        .ok_or("Window not found (timed out waiting)")?;

    if we_launched_it {
        if let Err(e) = kill_with_us(get_window_pid(hwnd)) {
            eprintln!("Warning: couldn't tie game lifetime to this process: {e}");
        }
    }

    let title = get_window_title(hwnd);
    let class = get_window_class_name(hwnd);
    println!("Found window:");
    println!("  HWND:  {:?}", hwnd);
    println!("  Title: \"{}\"", title);
    println!("  Class: \"{}\"", class);

    if class.contains("ConsoleWindowClass") {
        return Err(
            "Error: Found terminal window instead of game. Try a more specific title.".into(),
        );
    }

    let mut capture: Box<dyn CaptureBackend> = match config.backend {
        BackendType::Wgc => Box::new(WgcBackend::new(hwnd)?),
        BackendType::Dxgi => Box::new(DxgiBackend::new(hwnd)?),
        BackendType::Gdi => Box::new(GdiBackend::new(hwnd)),
    };

    println!("Starting stream. Ctrl+Q to quit, Ctrl+F to focus window.");
    std::thread::sleep(Duration::from_millis(500));

    let mut renderer = TerminalRenderer::new()?;
    let (mut term_w, mut term_h) = crossterm::terminal::size()?;
    let mut diff_buffer = DiffBuffer::new(term_w as u32, term_h as u32);
    let mut downscaled = Vec::new();
    let input_forwarder = InputForwarder::new(hwnd);

    let frame_duration = Duration::from_secs_f64(1.0 / config.fps as f64);
    let mut last_frame_time = Instant::now();

    let mut last_capture_w = 0;
    let mut last_capture_h = 0;

    loop {
        // Block until either an input event arrives or the next frame is due,
        // instead of spinning the CPU checking the clock in a tight loop.
        let remaining = frame_duration.saturating_sub(last_frame_time.elapsed());
        if event::poll(remaining)? {
            match event::read()? {
                Event::Key(key) if key.code == KeyCode::Char('q') && key.modifiers.contains(KeyModifiers::CONTROL) => break,
                Event::Key(key) if key.code == KeyCode::Char('f') && key.modifiers.contains(KeyModifiers::CONTROL) => {
                    input_forwarder.focus();
                }
                Event::Key(key) => {
                    if let Some(vk) = map_keycode(key.code) {
                        input_forwarder.send_key(vk, true);
                        input_forwarder.send_key(vk, false);
                    }
                }
                Event::Mouse(mouse) => {
                    if last_capture_w > 0 && last_capture_h > 0 {
                        let game_x =
                            (mouse.column as f32 / term_w as f32 * last_capture_w as f32) as u32;
                        let game_y =
                            (mouse.row as f32 / term_h as f32 * last_capture_h as f32) as u32;

                        match mouse.kind {
                            MouseEventKind::Down(btn) => {
                                input_forwarder.send_mouse_move(game_x, game_y);
                                input_forwarder.send_mouse_button(to_mouse_button(btn), true);
                            }
                            MouseEventKind::Up(btn) => {
                                input_forwarder.send_mouse_button(to_mouse_button(btn), false);
                            }
                            MouseEventKind::Drag(_) => {
                                input_forwarder.send_mouse_move(game_x, game_y);
                            }
                            MouseEventKind::ScrollUp => input_forwarder.send_mouse_scroll(1),
                            MouseEventKind::ScrollDown => input_forwarder.send_mouse_scroll(-1),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        if last_frame_time.elapsed() >= frame_duration {
            if let Some((w, h)) = renderer.check_resize()? {
                term_w = w;
                term_h = h;
                diff_buffer.resize(w as u32, h as u32);
            }

            if let Ok(frame) = capture.capture_frame() {
                last_capture_w = frame.width;
                last_capture_h = frame.height;

                downscale_into(&frame, term_w as u32, term_h as u32 * 2, &mut downscaled);
                diff_buffer.update(&downscaled);
                let diffs = diff_buffer.get_diffs();
                renderer.draw(diffs)?;
            }
            last_frame_time = Instant::now();
        }
    }

    Ok(())
}

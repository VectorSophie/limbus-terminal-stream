use clap::Parser;
use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use std::time::{Duration, Instant};

mod capture;
mod core;
mod input;
mod render;

use crate::capture::{
    window::{find_window_by_title, get_window_class_name, get_window_title},
    CaptureBackend, DxgiBackend, GdiBackend, WgcBackend,
};
use crate::core::config::{BackendType, Config};
use crate::input::{keyboard::map_keycode, InputForwarder};
use crate::render::{downscale, DiffBuffer, TerminalRenderer};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "Limbus Company")]
    window_title: String,

    #[arg(short, long, default_value_t = 30)]
    fps: u32,

    #[arg(short, long, default_value = "wgc")]
    backend: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let backend_type = match args.backend.as_str() {
        "wgc" => BackendType::Wgc,
        "dxgi" => BackendType::Dxgi,
        "gdi" => BackendType::Gdi,
        _ => BackendType::Wgc,
    };

    let config = Config {
        fps: args.fps,
        backend: backend_type,
        window_title: args.window_title.clone(),
        ..Default::default()
    };

    println!("Searching for window: {}...", config.window_title);
    let hwnd = find_window_by_title(&config.window_title).ok_or("Window not found")?;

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

    println!("Starting stream. Press 'q' to quit, 'f' to focus window.");
    std::thread::sleep(Duration::from_millis(500));

    let mut renderer = TerminalRenderer::new()?;
    let (mut term_w, mut term_h) = crossterm::terminal::size()?;
    let mut diff_buffer = DiffBuffer::new(term_w as u32, term_h as u32);
    let input_forwarder = InputForwarder::new(hwnd);

    let frame_duration = Duration::from_secs_f64(1.0 / config.fps as f64);
    let mut last_frame_time = Instant::now();

    let mut last_capture_w = 0;
    let mut last_capture_h = 0;

    loop {
        if event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Key(key) => {
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('f') => {
                            input_forwarder.focus();
                        }
                        code => {
                            if let Some(vk) = map_keycode(code) {
                                input_forwarder.send_key(vk, true);
                                input_forwarder.send_key(vk, false);
                            }
                        }
                    }
                }
                Event::Mouse(mouse) => {
                    if last_capture_w > 0 && last_capture_h > 0 {
                        let game_x = (mouse.column as f32 * (last_capture_w as f32 / term_w as f32)) as u32;
                        let game_y = (mouse.row as f32 * 2.0 * (last_capture_h as f32 / (term_h as f32 * 2.0))) as u32;

                        match mouse.kind {
                            MouseEventKind::Down(MouseButton::Left) => {
                                input_forwarder.send_mouse_move(game_x, game_y);
                                input_forwarder.send_mouse_button(true);
                            }
                            MouseEventKind::Up(MouseButton::Left) => {
                                input_forwarder.send_mouse_button(false);
                            }
                            MouseEventKind::Drag(MouseButton::Left) => {
                                input_forwarder.send_mouse_move(game_x, game_y);
                            }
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

                let downscaled = downscale(&frame, term_w as u32, term_h as u32 * 2);
                diff_buffer.update(&downscaled);
                let diffs = diff_buffer.get_diffs();
                renderer.draw(diffs)?;
            }
            last_frame_time = Instant::now();
        }
    }

    Ok(())
}

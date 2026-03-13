use clap::Parser;
use crossterm::event::{self, Event, KeyCode};
use std::time::{Duration, Instant};

mod capture;
mod core;
mod input;
mod render;

use crate::capture::{CaptureBackend, DxgiBackend, GdiBackend, window::find_window_by_title};
use crate::core::config::{BackendType, Config};
use crate::input::{InputForwarder, keyboard::map_keycode};
use crate::render::{DiffBuffer, downscale, TerminalRenderer};


#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "Limbus Company")]
    window_title: String,

    #[arg(short, long, default_value_t = 30)]
    fps: u32,

    #[arg(short, long, default_value = "dxgi")]
    backend: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let backend_type = match args.backend.as_str() {
        "dxgi" => BackendType::Dxgi,
        "gdi" => BackendType::Gdi,
        _ => BackendType::Dxgi,
    };

    let config = Config {
        fps: args.fps,
        backend: backend_type,
        window_title: args.window_title.clone(),
        ..Default::default()
    };

    println!("Searching for window: {}...", config.window_title);
    let hwnd = find_window_by_title(&config.window_title).ok_or("Window not found")?;
    println!("Found window: {:?}", hwnd);

    let mut capture: Box<dyn CaptureBackend> = match config.backend {
        BackendType::Dxgi => Box::new(DxgiBackend::new(hwnd)?),
        BackendType::Gdi => Box::new(GdiBackend::new(hwnd)),
        _ => Box::new(DxgiBackend::new(hwnd)?),
    };

    let mut renderer = TerminalRenderer::new()?;
    let (mut term_w, mut term_h) = crossterm::terminal::size()?;
    let mut diff_buffer = DiffBuffer::new(term_w as u32, term_h as u32);
    let input_forwarder = InputForwarder::new(hwnd);

    let frame_duration = Duration::from_secs_f64(1.0 / config.fps as f64);
    let mut last_frame_time = Instant::now();

    println!("Starting stream. Press 'q' to quit, 'f' to focus window.");

    loop {
        if event::poll(Duration::from_millis(1))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('f') => {
                        input_forwarder.focus();
                        println!("Focused window. Capturing keyboard...");
                    }
                    code => {
                        if let Some(vk) = map_keycode(code) {
                            input_forwarder.send_key(vk, true);
                            input_forwarder.send_key(vk, false);
                        }
                    }
                }
            }
        }

        if last_frame_time.elapsed() >= frame_duration {
            if let Some((w, h)) = renderer.check_resize()? {
                term_w = w;
                term_h = h;
                diff_buffer.resize(w as u32, h as u32);
            }

            match capture.capture_frame() {
                Ok(frame) => {
                    let downscaled = downscale(&frame, term_w as u32, term_h as u32 * 2);
                    diff_buffer.update(&downscaled);
                    let diffs = diff_buffer.get_diffs();
                    renderer.draw(diffs)?;
                }
                Err(_) => {}
            }
            last_frame_time = Instant::now();
        }
    }

    Ok(())
}

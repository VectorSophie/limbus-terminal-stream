//! Platform-independent checks of the render path (run on any OS).

use super::terminal::FrameComposer;
use crate::capture::Frame;
use vcts_ttylib::output::Renderer;
use vcts_ttylib::{Color, ColorMode};

type Rgb = (u8, u8, u8);

/// Pre-migration `downscale_into` + `DiffBuffer::update`, verbatim apart from
/// returning the cells: (fg, bg) per cell, always drawn as '▀'.
fn reference_cells(input: &Frame, tw: u32, th: u32) -> Vec<(Rgb, Rgb)> {
    let (target_width, target_height) = (tw, th * 2);
    let mut out = vec![0u8; (target_width * target_height * 4) as usize];
    let x_step = input.width as f32 / target_width as f32;
    let y_step = input.height as f32 / target_height as f32;
    for y in 0..target_height {
        let src_y = (y as f32 * y_step) as u32;
        let dest_y_offset = (y * target_width) as usize * 4;
        let src_y_offset = (src_y * input.width) as usize * 4;
        for x in 0..target_width {
            let src_x = (x as f32 * x_step) as u32;
            let dest_idx = dest_y_offset + (x as usize * 4);
            let src_idx = src_y_offset + (src_x as usize * 4);
            if src_idx + 3 < input.data.len() {
                out[dest_idx] = input.data[src_idx + 2];
                out[dest_idx + 1] = input.data[src_idx + 1];
                out[dest_idx + 2] = input.data[src_idx];
                out[dest_idx + 3] = input.data[src_idx + 3];
            }
        }
    }
    let mut cells = Vec::new();
    for y in 0..th {
        for x in 0..tw {
            let t = ((y * 2) * tw + x) as usize * 4;
            let b = ((y * 2 + 1) * tw + x) as usize * 4;
            cells.push(((out[t], out[t + 1], out[t + 2]), (out[b], out[b + 1], out[b + 2])));
        }
    }
    cells
}

fn noise_frame(w: u32, h: u32, seed: u64) -> Frame {
    let mut s = seed | 1;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..w * h {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        // Alpha deliberately random/zero: capture backends do not guarantee it.
        data.extend_from_slice(&(s as u32).to_le_bytes());
    }
    Frame { width: w, height: h, data }
}

#[test]
fn cells_match_pre_migration_pixel_for_pixel() {
    let sources = [(1920, 1080), (2560, 1440), (1366, 768), (1280, 720), (3840, 2160), (1600, 900), (800, 600), (100, 37)];
    let terms = [(80, 24), (120, 30), (160, 50), (240, 67), (211, 59), (37, 11), (300, 90)];
    for (i, &(sw, sh)) in sources.iter().enumerate() {
        let frame = noise_frame(sw, sh, 0x9E37_79B9_7F4A_7C15 ^ i as u64);
        for &(tw, th) in &terms {
            let mut comp = FrameComposer::new(tw, th);
            let fb = comp.compose(&frame);
            let want = reference_cells(&frame, tw as u32, th as u32);
            for y in 0..th {
                for x in 0..tw {
                    let c = fb.get(x as i32, y as i32).unwrap();
                    let (fg, bg) = want[y as usize * tw as usize + x as usize];
                    assert_eq!(c.ch(), '▀');
                    assert_eq!(c.fg, Color::Rgb(fg.0, fg.1, fg.2), "src {sw}x{sh} term {tw}x{th} cell {x},{y}");
                    assert_eq!(c.bg, Color::Rgb(bg.0, bg.1, bg.2), "src {sw}x{sh} term {tw}x{th} cell {x},{y}");
                }
            }
        }
    }
}

#[test]
fn black_frame_is_painted_on_first_draw_and_after_resize() {
    // Every cell (including black ones) must be painted on the first frame
    // and after a resize, as before the migration (the old diff buffer reset
    // to ' ' cells, which never equal a '▀' cell).
    let black = Frame { width: 64, height: 64, data: vec![0; 64 * 64 * 4] };
    let mut comp = FrameComposer::new(8, 4);
    let mut r = Renderer::new(ColorMode::TrueColor);
    let mut out = Vec::new();
    let st = r.render(comp.compose(&black), &mut out);
    assert!(st.full_redraw);
    assert_eq!(st.cells_written, 32);
    assert!(String::from_utf8_lossy(&out).contains("\x1b[2J"));

    out.clear();
    assert_eq!(r.render(comp.compose(&black), &mut out).bytes, 0, "unchanged frame writes nothing");

    comp.resize(10, 5);
    out.clear();
    let st = r.render(comp.compose(&black), &mut out);
    assert!(st.full_redraw, "resize clears the screen and repaints everything");
    assert_eq!(st.cells_written, 50);
}

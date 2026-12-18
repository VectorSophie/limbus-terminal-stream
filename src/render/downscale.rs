use crate::capture::Frame;
use vcts_ttylib::Color;
use vcts_ttylib::raster::PixelCanvas;

/// Downscales `input` (BGRA) into `canvas` (one pixel per half-block, i.e.
/// `term_w × 2·term_h`), reusing the canvas's allocation across calls.
/// The B/R swap happens here, once per *target* pixel, instead of once per source pixel
/// in the capture backend — the source frame can be 10-100x larger than the terminal grid.
///
/// Nearest neighbour with the same f32 stepping as before the vcts-ttylib migration, so
/// the sampled source pixels are unchanged. The alpha byte is ignored (GDI/DXGI captures
/// leave it undefined, often 0), which is why this does not use
/// `vcts_ttylib::raster::image::scale_into` (it treats alpha < 128 as transparent).
pub fn downscale_into(input: &Frame, canvas: &mut PixelCanvas) {
    let target_width = canvas.width() as u32;
    let target_height = canvas.height() as u32;
    if target_width == 0 || target_height == 0 {
        return;
    }

    let x_step = input.width as f32 / target_width as f32;
    let y_step = input.height as f32 / target_height as f32;
    let px = canvas.pixels_mut();

    for y in 0..target_height {
        let src_y = (y as f32 * y_step) as u32;
        let dest_y_offset = (y * target_width) as usize;
        let src_y_offset = (src_y * input.width) as usize * 4;

        for x in 0..target_width {
            let src_x = (x as f32 * x_step) as u32;
            let src_idx = src_y_offset + (src_x as usize * 4);

            if src_idx + 3 < input.data.len() {
                // input is BGRA
                let d = &input.data[src_idx..src_idx + 3];
                px[dest_y_offset + x as usize] = Some(Color::Rgb(d[2], d[1], d[0]));
            }
        }
    }
}

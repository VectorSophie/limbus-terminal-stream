use crate::capture::Frame;

/// Downscales `input` (BGRA) into `out` (RGBA), reusing `out`'s allocation across calls.
/// The B/R swap happens here, once per *target* pixel, instead of once per source pixel
/// in the capture backend — the source frame can be 10-100x larger than the terminal grid.
pub fn downscale_into(input: &Frame, target_width: u32, target_height: u32, out: &mut Vec<u8>) {
    let needed = (target_width * target_height * 4) as usize;
    if out.len() != needed {
        out.clear();
        out.resize(needed, 0);
    }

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
                // input is BGRA, out is RGBA
                out[dest_idx] = input.data[src_idx + 2];
                out[dest_idx + 1] = input.data[src_idx + 1];
                out[dest_idx + 2] = input.data[src_idx];
                out[dest_idx + 3] = input.data[src_idx + 3];
            }
        }
    }
}

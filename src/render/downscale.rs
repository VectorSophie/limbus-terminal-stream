use crate::capture::Frame;

pub fn downscale(input: &Frame, target_width: u32, target_height: u32) -> Frame {
    let mut output_data = vec![0u8; (target_width * target_height * 4) as usize];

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
                output_data[dest_idx] = input.data[src_idx];
                output_data[dest_idx + 1] = input.data[src_idx + 1];
                output_data[dest_idx + 2] = input.data[src_idx + 2];
                output_data[dest_idx + 3] = input.data[src_idx + 3];
            }
        }
    }

    Frame {
        width: target_width,
        height: target_height,
        data: output_data,
    }
}

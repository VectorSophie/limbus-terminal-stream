use crate::capture::Frame;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub fg: (u8, u8, u8),
    pub bg: (u8, u8, u8),
    pub ch: char,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            fg: (0, 0, 0),
            bg: (0, 0, 0),
            ch: ' ',
        }
    }
}

pub struct DiffBuffer {
    pub width: u32,
    pub height: u32,
    prev_buffer: Vec<Cell>,
    curr_buffer: Vec<Cell>,
}

impl DiffBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            prev_buffer: vec![Cell::default(); size],
            curr_buffer: vec![Cell::default(); size],
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let size = (width * height) as usize;
        self.width = width;
        self.height = height;
        self.prev_buffer = vec![Cell::default(); size];
        self.curr_buffer = vec![Cell::default(); size];
    }

    pub fn update(&mut self, frame: &Frame) {
        for y in 0..self.height {
            for x in 0..self.width {
                let top_idx = ((y * 2) * self.width + x) as usize * 4;
                let bot_idx = ((y * 2 + 1) * self.width + x) as usize * 4;

                if bot_idx + 3 < frame.data.len() {
                    let fg = (
                        frame.data[top_idx],
                        frame.data[top_idx + 1],
                        frame.data[top_idx + 2],
                    );
                    let bg = (
                        frame.data[bot_idx],
                        frame.data[bot_idx + 1],
                        frame.data[bot_idx + 2],
                    );

                    self.curr_buffer[(y * self.width + x) as usize] = Cell { fg, bg, ch: '▀' };
                }
            }
        }
    }

    pub fn get_diffs(&mut self) -> Vec<(u32, u32, Cell)> {
        let mut diffs = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = (y * self.width + x) as usize;
                if self.curr_buffer[idx] != self.prev_buffer[idx] {
                    diffs.push((x, y, self.curr_buffer[idx]));
                    self.prev_buffer[idx] = self.curr_buffer[idx];
                }
            }
        }
        diffs
    }
}

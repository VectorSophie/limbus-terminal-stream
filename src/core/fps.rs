use std::time::Instant;

#[allow(dead_code)]
pub struct FpsCounter {

    last_tick: Instant,
    frames: u32,
    pub current_fps: f64,
}

impl FpsCounter {
    #[allow(dead_code)]
    pub fn new() -> Self {

        Self {
            last_tick: Instant::now(),
            frames: 0,
            current_fps: 0.0,
        }
    }

    #[allow(dead_code)]
    pub fn tick(&mut self) {

        self.frames += 1;
        let elapsed = self.last_tick.elapsed();
        if elapsed.as_secs_f64() >= 1.0 {
            self.current_fps = self.frames as f64 / elapsed.as_secs_f64();
            self.frames = 0;
            self.last_tick = Instant::now();
        }
    }
}

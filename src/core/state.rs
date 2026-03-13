use std::time::Duration;

#[allow(dead_code)]
pub struct State {

    pub running: bool,
    pub capture_mode: bool,
    pub current_fps: f64,
    pub last_frame_time: Duration,
}

impl Default for State {
    fn default() -> Self {
        Self {
            running: true,
            capture_mode: false,
            current_fps: 0.0,
            last_frame_time: Duration::from_secs(0),
        }
    }
}

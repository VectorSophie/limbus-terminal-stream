pub mod dxgi;
pub mod gdi;
pub mod wgc;
pub mod window;

pub use dxgi::DxgiBackend;
pub use gdi::GdiBackend;
pub use wgc::WgcBackend;

#[derive(Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>, // BGRA8 (native Win32 surface layout; swapped to RGB in downscale())
}

pub trait CaptureBackend {
    fn capture_frame(&mut self) -> Result<Frame, Box<dyn std::error::Error>>;
}

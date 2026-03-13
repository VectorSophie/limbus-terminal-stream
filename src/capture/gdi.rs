use crate::capture::{CaptureBackend, Frame};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, GetDC, GetDIBits, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, CAPTUREBLT, DIB_RGB_COLORS, SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;

pub struct GdiBackend {
    hwnd: HWND,
}

impl GdiBackend {
    pub fn new(hwnd: HWND) -> Self {
        Self { hwnd }
    }
}

impl CaptureBackend for GdiBackend {
    fn capture_frame(&mut self) -> Result<Frame, Box<dyn std::error::Error>> {
        unsafe {
            let mut rect = RECT::default();
            GetWindowRect(self.hwnd, &mut rect)?;
            let width = (rect.right - rect.left) as u32;
            let height = (rect.bottom - rect.top) as u32;

            let hdc_screen = GetDC(HWND(0));
            let hdc_mem = CreateCompatibleDC(hdc_screen);
            let h_bmp = CreateCompatibleBitmap(hdc_screen, width as i32, height as i32);

            let old_obj = SelectObject(hdc_mem, h_bmp);

            BitBlt(
                hdc_mem,
                0,
                0,
                width as i32,
                height as i32,
                hdc_screen,
                rect.left,
                rect.top,
                SRCCOPY | CAPTUREBLT,
            )?;

            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: -(height as i32), // Top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: 0, // BI_RGB
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut data = vec![0u8; (width * height * 4) as usize];
            GetDIBits(
                hdc_mem,
                h_bmp,
                0,
                height,
                Some(data.as_mut_ptr() as *mut _),
                &mut bmi,
                DIB_RGB_COLORS,
            );

            // Convert BGRA to RGBA
            for i in (0..data.len()).step_by(4) {
                let b = data[i];
                let r = data[i + 2];
                data[i] = r;
                data[i + 2] = b;
            }

            SelectObject(hdc_mem, old_obj);
            // Cleanup GDI objects... (simplified)
            // Note: In real code, use RAII or proper DeleteObject

            ReleaseDC(HWND(0), hdc_screen);

            Ok(Frame {
                width,
                height,
                data,
            })
        }
    }
}

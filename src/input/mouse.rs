use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
};

pub fn get_client_rect_and_screen_origin(hwnd: HWND) -> (RECT, POINT) {
    let mut rect = RECT::default();
    let mut origin = POINT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rect);
        let _ = ClientToScreen(hwnd, &mut origin);
    }
    (rect, origin)
}

pub fn normalize_coordinates(x: i32, y: i32) -> (i32, i32) {
    let screen_width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let screen_height = unsafe { GetSystemMetrics(SM_CYSCREEN) };

    // Use floating point math for better precision before converting to Win32 normalized range (0-65535)
    // This is necessary because the target normalized range is large (65535) and integer division
    // would cause significant rounding errors when mapping from typical screen resolutions.
    let norm_x = ((x as f64 * 65535.0) / (screen_width - 1) as f64) as i32;
    let norm_y = ((y as f64 * 65535.0) / (screen_height - 1) as f64) as i32;

    (norm_x.clamp(0, 65535), norm_y.clamp(0, 65535))
}

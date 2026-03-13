use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

#[allow(dead_code)]
pub fn normalize_coordinates(x: i32, y: i32) -> (i32, i32) {
    let screen_width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let screen_height = unsafe { GetSystemMetrics(SM_CYSCREEN) };

    let norm_x = (x * 65535) / screen_width;
    let norm_y = (y * 65535) / screen_height;

    (norm_x, norm_y)
}

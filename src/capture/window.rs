use std::time::{Duration, Instant};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};

/// Polls for the window until it appears or `timeout` elapses.
/// Covers both "game is still booting" and "user hasn't opened it yet".
pub fn wait_for_window(target_title: &str, timeout: Duration) -> Option<HWND> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(hwnd) = find_window_by_title(target_title) {
            return Some(hwnd);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

struct SearchContext<'a> {
    title: &'a str,
    current_pid: u32,
    result: Option<HWND>,
}

pub fn find_window_by_title(target_title: &str) -> Option<HWND> {
    let target_title_lower = target_title.to_lowercase();
    let current_pid = unsafe { GetCurrentProcessId() };

    let mut ctx = SearchContext {
        title: &target_title_lower,
        current_pid,
        result: None,
    };

    unsafe {
        let _ = EnumWindows(
            Some(enum_window_callback),
            LPARAM(&mut ctx as *mut _ as isize),
        );
    }

    ctx.result
}

pub fn get_window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid
}

pub fn get_window_class_name(hwnd: HWND) -> String {
    unsafe {
        let mut class_text: [u16; 512] = [0; 512];
        let class_len = GetClassNameW(hwnd, &mut class_text);
        String::from_utf16_lossy(&class_text[..class_len as usize])
    }
}

pub fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let mut text: [u16; 512] = [0; 512];
        let len = GetWindowTextW(hwnd, &mut text);
        String::from_utf16_lossy(&text[..len as usize])
    }
}

extern "system" fn enum_window_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let ctx = &mut *(lparam.0 as *mut SearchContext);

        let mut process_id = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut process_id));

        if process_id == ctx.current_pid {
            return BOOL(1);
        }

        if IsWindowVisible(hwnd).as_bool() {
            let mut text: [u16; 512] = [0; 512];
            let len = GetWindowTextW(hwnd, &mut text);
            if len > 0 {
                let title = String::from_utf16_lossy(&text[..len as usize]).to_lowercase();

                let mut class_text: [u16; 512] = [0; 512];
                let class_len = GetClassNameW(hwnd, &mut class_text);
                let class_name = String::from_utf16_lossy(&class_text[..class_len as usize]);

                if title.contains(ctx.title) {
                    if class_name == "UnityWndClass" {
                        ctx.result = Some(hwnd);
                        return BOOL(0);
                    }

                    if ctx.result.is_none()
                        && !class_name.contains("Terminal")
                        && !class_name.contains("Console")
                    {
                        ctx.result = Some(hwnd);
                    }
                }
            }
        }
    }
    BOOL(1)
}

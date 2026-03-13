use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, IsWindowVisible};

struct SearchContext<'a> {
    title: &'a str,
    result: Option<HWND>,
}

pub fn find_window_by_title(target_title: &str) -> Option<HWND> {
    let target_title_lower = target_title.to_lowercase();
    let mut ctx = SearchContext {
        title: &target_title_lower,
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

extern "system" fn enum_window_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let ctx = &mut *(lparam.0 as *mut SearchContext);

        if IsWindowVisible(hwnd).as_bool() {
            let mut text: [u16; 512] = [0; 512];
            let len = GetWindowTextW(hwnd, &mut text);
            if len > 0 {
                let title = String::from_utf16_lossy(&text[..len as usize]).to_lowercase();
                if title.contains(ctx.title) {
                    ctx.result = Some(hwnd);
                    return BOOL(0); // Stop enumerating
                }
            }
        }
    }
    BOOL(1) // Continue enumerating
}

use crossterm::event::KeyCode;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_A, VK_B, VK_BACK, VK_C, VK_D, VK_E, VK_ESCAPE, VK_F, VK_G, VK_H, VK_I, VK_J,
    VK_K, VK_L, VK_M, VK_N, VK_O, VK_P, VK_Q, VK_R, VK_RETURN, VK_S, VK_T, VK_TAB, VK_U, VK_V,
    VK_W, VK_X, VK_Y, VK_Z,
};

pub fn map_keycode(code: KeyCode) -> Option<VIRTUAL_KEY> {
    match code {
        KeyCode::Char('a') | KeyCode::Char('A') => Some(VK_A),
        KeyCode::Char('b') | KeyCode::Char('B') => Some(VK_B),
        KeyCode::Char('c') | KeyCode::Char('C') => Some(VK_C),
        KeyCode::Char('d') | KeyCode::Char('D') => Some(VK_D),
        KeyCode::Char('e') | KeyCode::Char('E') => Some(VK_E),
        KeyCode::Char('f') | KeyCode::Char('F') => Some(VK_F),
        KeyCode::Char('g') | KeyCode::Char('G') => Some(VK_G),
        KeyCode::Char('h') | KeyCode::Char('H') => Some(VK_H),
        KeyCode::Char('i') | KeyCode::Char('I') => Some(VK_I),
        KeyCode::Char('j') | KeyCode::Char('J') => Some(VK_J),
        KeyCode::Char('k') | KeyCode::Char('K') => Some(VK_K),
        KeyCode::Char('l') | KeyCode::Char('L') => Some(VK_L),
        KeyCode::Char('m') | KeyCode::Char('M') => Some(VK_M),
        KeyCode::Char('n') | KeyCode::Char('N') => Some(VK_N),
        KeyCode::Char('o') | KeyCode::Char('O') => Some(VK_O),
        KeyCode::Char('p') | KeyCode::Char('P') => Some(VK_P),
        KeyCode::Char('q') | KeyCode::Char('Q') => Some(VK_Q),
        KeyCode::Char('r') | KeyCode::Char('R') => Some(VK_R),
        KeyCode::Char('s') | KeyCode::Char('S') => Some(VK_S),
        KeyCode::Char('t') | KeyCode::Char('T') => Some(VK_T),
        KeyCode::Char('u') | KeyCode::Char('U') => Some(VK_U),
        KeyCode::Char('v') | KeyCode::Char('V') => Some(VK_V),
        KeyCode::Char('w') | KeyCode::Char('W') => Some(VK_W),
        KeyCode::Char('x') | KeyCode::Char('X') => Some(VK_X),
        KeyCode::Char('y') | KeyCode::Char('Y') => Some(VK_Y),
        KeyCode::Char('z') | KeyCode::Char('Z') => Some(VK_Z),
        KeyCode::Enter => Some(VK_RETURN),
        KeyCode::Esc => Some(VK_ESCAPE),
        KeyCode::Backspace => Some(VK_BACK),
        KeyCode::Tab => Some(VK_TAB),
        _ => None,
    }
}

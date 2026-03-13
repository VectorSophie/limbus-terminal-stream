use crate::render::diff_buffer::Cell;
use crossterm::{
    cursor,
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    style::{Color, SetBackgroundColor, SetForegroundColor},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{stdout, Write};

pub struct TerminalRenderer {
    width: u16,
    height: u16,
}

impl TerminalRenderer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (width, height) = terminal::size()?;
        terminal::enable_raw_mode()?;
        execute!(
            stdout(),
            EnterAlternateScreen,
            cursor::Hide,
            EnableMouseCapture
        )?;
        Ok(Self { width, height })
    }

    pub fn draw(&mut self, diffs: Vec<(u32, u32, Cell)>) -> Result<(), Box<dyn std::error::Error>> {
        let mut out = stdout();

        let mut last_fg = None;
        let mut last_bg = None;
        let mut last_pos = None;

        for (x, y, cell) in diffs {
            if last_pos != Some((x.saturating_sub(1), y)) {
                execute!(out, cursor::MoveTo(x as u16, y as u16))?;
            }

            if last_fg != Some(cell.fg) {
                execute!(
                    out,
                    SetForegroundColor(Color::Rgb {
                        r: cell.fg.0,
                        g: cell.fg.1,
                        b: cell.fg.2,
                    })
                )?;
                last_fg = Some(cell.fg);
            }

            if last_bg != Some(cell.bg) {
                execute!(
                    out,
                    SetBackgroundColor(Color::Rgb {
                        r: cell.bg.0,
                        g: cell.bg.1,
                        b: cell.bg.2,
                    })
                )?;
                last_bg = Some(cell.bg);
            }

            write!(out, "{}", cell.ch)?;
            last_pos = Some((x, y));
        }
        out.flush()?;
        Ok(())
    }

    pub fn check_resize(&mut self) -> Result<Option<(u16, u16)>, Box<dyn std::error::Error>> {
        let (w, h) = terminal::size()?;
        if w != self.width || h != self.height {
            self.width = w;
            self.height = h;
            Ok(Some((w, h)))
        } else {
            Ok(None)
        }
    }
}

impl Drop for TerminalRenderer {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(
            stdout(),
            LeaveAlternateScreen,
            cursor::Show,
            DisableMouseCapture
        );
    }
}

use crate::capture::Frame;
use crate::render::downscale::downscale_into;
use crossterm::terminal;
use std::io::stdout;
use vcts_ttylib::output::Renderer;
use vcts_ttylib::raster::{PixelCanvas, compose_halfblock};
use vcts_ttylib::session::crossterm_backend::{self, CrosstermBackend, restore_if_active};
use vcts_ttylib::session::{Session, SessionOptions, install_panic_hook};
use vcts_ttylib::{Color, ColorMode, FrameBuffer};

/// Downscaled frame → half-block cells (`▀`, fg = upper pixel, bg = lower pixel).
pub struct FrameComposer {
    pub canvas: PixelCanvas,
    pub fb: FrameBuffer,
}

impl FrameComposer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            canvas: PixelCanvas::for_halfblock(width, height),
            fb: FrameBuffer::new(width, height),
        }
    }

    pub fn size(&self) -> (u16, u16) {
        self.fb.size()
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.fb.resize(width, height);
        self.canvas.resize(width, height.saturating_mul(2));
    }

    pub fn compose(&mut self, frame: &Frame) -> &FrameBuffer {
        downscale_into(frame, &mut self.canvas);
        compose_halfblock(&self.canvas, &mut self.fb, 0, 0, Color::Default);
        &self.fb
    }
}

pub struct TerminalRenderer {
    composer: FrameComposer,
    renderer: Renderer,
    // Declared last: restores the terminal after everything else is dropped.
    _session: Session<CrosstermBackend>,
}

impl TerminalRenderer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (width, height) = terminal::size()?;
        let session = crossterm_backend::enter(SessionOptions::fullscreen().with_mouse(true))?;
        install_panic_hook(restore_if_active);
        Ok(Self {
            composer: FrameComposer::new(width, height),
            // The stream is always 24-bit colour (see README requirements).
            renderer: Renderer::new(ColorMode::TrueColor),
            _session: session,
        })
    }

    /// Downscale, diff against the previous frame and write the changes in one write.
    pub fn draw(&mut self, frame: &Frame) -> Result<(), Box<dyn std::error::Error>> {
        let fb = self.composer.compose(frame);
        self.renderer.present(fb, &mut stdout().lock())?;
        Ok(())
    }

    /// Resizes the buffers when the terminal size changed; the next `draw`
    /// is then a full redraw (screen cleared first).
    pub fn check_resize(&mut self) -> Result<Option<(u16, u16)>, Box<dyn std::error::Error>> {
        let (w, h) = terminal::size()?;
        if (w, h) != self.composer.size() {
            self.composer.resize(w, h);
            Ok(Some((w, h)))
        } else {
            Ok(None)
        }
    }
}

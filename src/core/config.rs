#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum BackendType {
    Dxgi,
    Wgc,
    Gdi,
}

#[allow(dead_code)]
pub enum RenderMode {
    Block,
    Braille,
}

#[allow(dead_code)]
pub struct Config {
    pub fps: u32,
    pub backend: BackendType,
    pub render_mode: RenderMode,
    pub window_title: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fps: 30,
            backend: BackendType::Dxgi,
            render_mode: RenderMode::Block,
            window_title: "Limbus Company".to_string(),
        }
    }
}

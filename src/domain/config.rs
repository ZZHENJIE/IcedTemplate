use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    pub main_window: Window,
    pub logging: Logging,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            main_window: Window::default(),
            logging: Logging::default(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Logging {
    pub level: String,
    pub iced_wgpu_level: String,
    pub iced_winit_level: String,
}

impl Default for Logging {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            iced_wgpu_level: "error".to_string(),
            iced_winit_level: "error".to_string(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Window {
    pub pos_x: Option<f32>,
    pub pos_y: Option<f32>,
    pub width: f32,
    pub height: f32,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            pos_x: None,
            pos_y: None,
            width: 800.0,
            height: 600.0,
        }
    }
}

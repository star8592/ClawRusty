/// Audio configuration.
#[derive(Debug, Clone)]
pub struct AudioConfig {
    /// Master volume 0.0 - 1.0
    pub master_volume: f32,
    /// Music volume 0.0 - 1.0
    pub music_volume: f32,
    /// SFX volume 0.0 - 1.0
    pub sfx_volume: f32,
    /// Whether audio is enabled
    pub enabled: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        AudioConfig {
            master_volume: 1.0,
            music_volume: 0.8,
            sfx_volume: 1.0,
            enabled: true,
        }
    }
}

/// Display/window configuration.
#[derive(Debug, Clone)]
pub struct DisplayConfig {
    pub window_width: u32,
    pub window_height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        DisplayConfig {
            window_width: 800,
            window_height: 600,
            fullscreen: false,
            vsync: true,
        }
    }
}

/// Path configuration for game assets.
#[derive(Debug, Clone)]
pub struct PathConfig {
    /// Path to the main REZ archive file
    pub rez_path: String,
    /// Path to save games directory
    pub save_dir: String,
}

impl Default for PathConfig {
    fn default() -> Self {
        PathConfig {
            rez_path: String::from("CLAW.REZ"),
            save_dir: String::from("saves"),
        }
    }
}

/// Complete game configuration.
#[derive(Debug, Clone, Default)]
pub struct GameConfig {
    pub display: DisplayConfig,
    pub audio: AudioConfig,
    pub paths: PathConfig,
}

impl GameConfig {
    pub fn new() -> Self {
        GameConfig::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = GameConfig::new();
        assert_eq!(config.display.window_width, 800);
        assert_eq!(config.display.window_height, 600);
        assert!(!config.display.fullscreen);
        assert_eq!(config.audio.master_volume, 1.0);
        assert!(config.audio.enabled);
        assert_eq!(config.paths.rez_path, "CLAW.REZ");
    }
}

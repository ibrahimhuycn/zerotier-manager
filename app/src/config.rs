//! Tokenless, non-critical configuration: window size and the last network opened.
//!
//! Deleting the file is harmless: every field has a default. The API token is
//! never written here — it lives in the Secret Service.

use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("could not read the config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not parse the config file: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("could not write the config file: {0}")]
    Serialize(#[from] toml::ser::Error),
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Config {
    #[serde(default)]
    pub window: WindowSize,
    #[serde(default)]
    pub last_network_id: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WindowSize {
    #[serde(default)]
    pub width: i32,
    #[serde(default)]
    pub height: i32,
}

impl WindowSize {
    const MIN_WIDTH: i32 = 320;
    const MIN_HEIGHT: i32 = 240;
    const MAX: i32 = 4000;

    fn clamped(self) -> Self {
        Self {
            width: clamp_dimension(self.width, Self::MIN_WIDTH),
            height: clamp_dimension(self.height, Self::MIN_HEIGHT),
        }
    }

    /// A remembered size worth restoring; (0, 0) means "never set".
    pub fn is_set(self) -> bool {
        self.width > 0 && self.height > 0
    }
}

fn clamp_dimension(value: i32, minimum: i32) -> i32 {
    if value <= 0 {
        0
    } else {
        value.clamp(minimum, WindowSize::MAX)
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text)?;
        Ok(config.clamped())
    }

    fn clamped(mut self) -> Self {
        self.window = self.window.clamped();
        self
    }

    pub fn load_from(path: &Path) -> Result<Self, ConfigError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub fn save_to(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, toml::to_string(self)?)?;
        Ok(())
    }

    pub fn path_in(base: &Path) -> PathBuf {
        base.join("zerotier-manager").join("config.toml")
    }

    pub fn default_path() -> PathBuf {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        Self::path_in(&base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_is_the_default() {
        let missing = std::env::temp_dir().join("ztm-does-not-exist/config.toml");
        assert_eq!(Config::load_from(&missing).unwrap(), Config::default());
    }

    #[test]
    fn parses_window_and_last_network() {
        let config = Config::parse(
            r#"
last_network_id = "8056c2e21c000001"

[window]
width = 900
height = 600
"#,
        )
        .unwrap();
        assert_eq!(config.last_network_id.as_deref(), Some("8056c2e21c000001"));
        assert_eq!(config.window.width, 900);
        assert_eq!(config.window.height, 600);
        assert!(config.window.is_set());
    }

    #[test]
    fn clamps_absurd_window_sizes() {
        let config = Config::parse("[window]\nwidth = 999999\nheight = 1\n").unwrap();
        assert_eq!(config.window.width, 4000);
        assert_eq!(config.window.height, 240);
    }

    #[test]
    fn leaves_absent_window_size_alone() {
        let config = Config::parse("").unwrap();
        assert_eq!(config.window, WindowSize::default());
        assert_eq!(config.last_network_id, None);
        assert!(!config.window.is_set());
    }

    #[test]
    fn ignores_unknown_keys() {
        let config =
            Config::parse("future_option = true\n[window]\nwidth = 800\nheight = 600\n").unwrap();
        assert_eq!(config.window.width, 800);
    }

    #[test]
    fn serialized_config_never_mentions_a_token() {
        let text = toml::to_string(&Config::default()).unwrap();
        assert!(!text.contains("token"), "{text}");
    }

    #[test]
    fn round_trips_through_disk() {
        let dir = std::env::temp_dir().join(format!("ztm-config-{}", std::process::id()));
        let path = Config::path_in(&dir);
        let config = Config {
            window: WindowSize {
                width: 1024,
                height: 700,
            },
            last_network_id: Some("8056c2e21c000001".into()),
        };
        config.save_to(&path).unwrap();
        assert_eq!(Config::load_from(&path).unwrap(), config);
        assert!(path.ends_with("zerotier-manager/config.toml"), "{path:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

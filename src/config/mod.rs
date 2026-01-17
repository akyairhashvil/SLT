pub mod paths;
pub mod settings;

use std::fs;
use std::path::PathBuf;

use crate::config::paths::config_dir;
use crate::config::settings::Settings;

pub fn load_settings() -> anyhow::Result<Settings> {
    let config_path = config_dir()
        .map(|d| d.join("config.toml"))
        .unwrap_or_else(|| PathBuf::from("config.toml"));

    if config_path.exists() {
        let content = fs::read_to_string(config_path)?;
        let settings: Settings = toml::from_str(&content)?;
        Ok(settings)
    } else {
        Ok(Settings::default())
    }
}

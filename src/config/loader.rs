use crate::models::AppConfig;
use anyhow::{Context, Result};
use dirs::config_dir;
use std::fs;
use std::path::PathBuf;

pub fn config_path() -> Result<PathBuf> {
    let config_dir = config_dir()
        .context("Could not determine config directory")?;
    Ok(config_dir.join("todo-cli").join("config.toml"))
}

pub fn load_config() -> Result<AppConfig> {
    let path = config_path()?;

    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let content = fs::read_to_string(&path)
        .context("Failed to read config file")?;

    let config: AppConfig = toml::from_str(&content)
        .context("Failed to parse config file")?;

    Ok(config)
}

pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .context("Failed to create config directory")?;
    }

    let content = toml::to_string_pretty(config)
        .context("Failed to serialize config")?;

    fs::write(&path, content)
        .context("Failed to write config file")?;

    Ok(())
}

pub fn get_data_dir() -> Result<PathBuf> {
    let data_dir = dirs::data_dir()
        .context("Could not determine data directory")?;
    Ok(data_dir.join("todo-cli"))
}

pub fn get_todos_path() -> Result<PathBuf> {
    let data_dir = get_data_dir()?;
    Ok(data_dir.join("todos.json"))
}

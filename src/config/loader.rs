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

pub fn get_config_value(key: &str) -> Result<String> {
    let config = load_config()?;
    
    match key {
        "default_priority" => Ok(config.defaults.priority),
        "default_category" => Ok(config.defaults.category),
        "date_format" => Ok(config.defaults.date_format),
        "time_format" => Ok(config.defaults.time_format),
        "auto_backup" => Ok(config.storage.auto_backup.to_string()),
        "backup_count" => Ok(config.storage.backup_count.to_string()),
        "pretty_json" => Ok(config.storage.pretty_json.to_string()),
        "theme" => Ok(config.display.theme),
        "show_timestamps" => Ok(config.display.show_timestamps.to_string()),
        "show_category" => Ok(config.display.show_category.to_string()),
        "show_tags" => Ok(config.display.show_tags.to_string()),
        "highlight_overdue" => Ok(config.display.highlight_overdue.to_string()),
        "confirm_delete" => Ok(config.behavior.confirm_delete.to_string()),
        "enable_undo" => Ok(config.behavior.enable_undo.to_string()),
        _ => Err(anyhow::anyhow!("Unknown config key: {}", key)),
    }
}

pub fn set_config_value(key: &str, value: &str) -> Result<()> {
    let mut config = load_config()?;
    
    match key {
        "default_priority" => config.defaults.priority = value.to_string(),
        "default_category" => config.defaults.category = value.to_string(),
        "date_format" => config.defaults.date_format = value.to_string(),
        "time_format" => config.defaults.time_format = value.to_string(),
        "auto_backup" => config.storage.auto_backup = value.parse()?,
        "backup_count" => config.storage.backup_count = value.parse()?,
        "pretty_json" => config.storage.pretty_json = value.parse()?,
        "theme" => config.display.theme = value.to_string(),
        "show_timestamps" => config.display.show_timestamps = value.parse()?,
        "show_category" => config.display.show_category = value.parse()?,
        "show_tags" => config.display.show_tags = value.parse()?,
        "highlight_overdue" => config.display.highlight_overdue = value.parse()?,
        "confirm_delete" => config.behavior.confirm_delete = value.parse()?,
        "enable_undo" => config.behavior.enable_undo = value.parse()?,
        _ => return Err(anyhow::anyhow!("Unknown config key: {}", key)),
    }
    
    save_config(&config)?;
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

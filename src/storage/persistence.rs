use crate::models::Todo;
use anyhow::{Context, Result};
use serde_json;
use std::fs;
use std::path::Path;

pub fn load_todos(path: &Path) -> Result<Vec<Todo>> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path)
        .context("Failed to read todos file")?;
    
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    let todos: Vec<Todo> = serde_json::from_str(&content)
        .context("Failed to deserialize todos")?;
    
    Ok(todos)
}

pub fn save_todos(path: &Path, todos: &[Todo], pretty: bool) -> Result<()> {
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .context("Failed to create storage directory")?;
    }

    let json = if pretty {
        serde_json::to_string_pretty(todos)
    } else {
        serde_json::to_string(todos)
    }
    .context("Failed to serialize todos")?;

    // Write to temp file first for atomic writes
    let temp_path = format!("{}.tmp", path.display());
    fs::write(&temp_path, &json)
        .context("Failed to write to temporary file")?;

    // Create backup before overwriting
    if path.exists() {
        let backup_path = format!("{}.bak", path.display());
        fs::copy(path, &backup_path)
            .context("Failed to create backup")?;
    }

    // Atomic rename
    fs::rename(&temp_path, path)
        .context("Failed to finalize write")?;

    Ok(())
}

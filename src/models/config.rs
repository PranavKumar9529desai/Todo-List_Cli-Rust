use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub defaults: Defaults,
    pub storage: Storage,
    pub display: Display,
    pub behavior: Behavior,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Defaults {
    pub priority: String,
    pub category: String,
    pub date_format: String,
    pub time_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Storage {
    pub auto_backup: bool,
    pub backup_count: usize,
    pub pretty_json: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Display {
    pub theme: String,
    pub show_timestamps: bool,
    pub show_category: bool,
    pub show_tags: bool,
    pub highlight_overdue: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Behavior {
    pub confirm_delete: bool,
    pub enable_undo: bool,
    pub auto_complete_threshold: u32,
}

impl AppConfig {
    pub fn default() -> Self {
        AppConfig {
            defaults: Defaults {
                priority: "Medium".to_string(),
                category: "General".to_string(),
                date_format: "%Y-%m-%d".to_string(),
                time_format: "%H:%M".to_string(),
            },
            storage: Storage {
                auto_backup: true,
                backup_count: 5,
                pretty_json: true,
            },
            display: Display {
                theme: "auto".to_string(),
                show_timestamps: false,
                show_category: true,
                show_tags: true,
                highlight_overdue: true,
            },
            behavior: Behavior {
                confirm_delete: true,
                enable_undo: false,
                auto_complete_threshold: 7,
            },
        }
    }
}

use colored::Colorize;

pub struct PriorityColors;

impl PriorityColors {
    pub fn high() -> String {
        "High".red().to_string()
    }

    pub fn medium() -> String {
        "Medium".yellow().to_string()
    }

    pub fn low() -> String {
        "Low".green().to_string()
    }
}

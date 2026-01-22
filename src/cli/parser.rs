use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A state-of-the-art todo list CLI", long_about = None)]
#[command(version)]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a new todo
    Add {
        /// Todo text
        text: String,

        /// Priority: Low, Medium, High
        #[arg(long)]
        priority: Option<String>,

        /// Due date (YYYY-MM-DD format)
        #[arg(long)]
        due: Option<String>,

        /// Category
        #[arg(long)]
        category: Option<String>,

        /// Tags (can use multiple times)
        #[arg(long)]
        tag: Option<Vec<String>>,
    },

    /// List all todos
    List {
        /// Show all todos including completed
        #[arg(long)]
        all: bool,

        /// Show only completed todos
        #[arg(long)]
        completed: bool,

        /// Sort by: id, priority, due_date, created_at
        #[arg(long)]
        sort: Option<String>,

        /// Order: asc, desc
        #[arg(long)]
        order: Option<String>,
    },

    /// Mark a todo as complete
    Complete {
        /// Todo ID(s)
        ids: Vec<u32>,
    },

    /// Remove a todo
    Remove {
        /// Todo ID(s)
        ids: Vec<u32>,

        /// Force delete without confirmation
        #[arg(long)]
        force: bool,
    },

    /// Edit a todo
    Edit {
        /// Todo ID
        id: u32,

        /// New todo text
        #[arg(long)]
        text: Option<String>,

        /// New priority
        #[arg(long)]
        priority: Option<String>,

        /// New due date
        #[arg(long)]
        due: Option<String>,

        /// New category
        #[arg(long)]
        category: Option<String>,
    },

    /// Search todos
    Search {
        /// Search query
        query: String,

        /// Search in field: text, category, tags
        #[arg(long)]
        r#in: Option<String>,
    },

    /// Filter todos
    Filter {
        /// Filter by priority
        #[arg(long)]
        priority: Option<String>,

        /// Filter by category
        #[arg(long)]
        category: Option<String>,

        /// Show only overdue todos
        #[arg(long)]
        overdue: bool,
    },

    /// Show statistics
    Stats {
        /// Show today's todos
        #[arg(long)]
        today: bool,

        /// Show upcoming (7 days)
        #[arg(long)]
        upcoming: bool,
    },

    /// Manage configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Get config value
    Get { key: String },

    /// Set config value
    Set { key: String, value: String },

    /// Show full config
    Show,

    /// Reset to defaults
    Reset,
}

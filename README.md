# Todo CLI - A State-of-the-Art Command Line Todo Manager

A powerful, feature-rich todo list manager written in Rust. Manage your tasks efficiently from the command line with priority support, due dates, categories, and more.

## Features

✨ **Core Features:**
- ✅ Add, list, edit, complete, and remove todos
- 🎯 Priority levels (High, Medium, Low)
- 📅 Due date support with date parsing
- 🏷️ Categories and tags for organization
- 🔍 Full-text search across todos
- 🎨 Color-coded output for better visualization
- ⚡ Lightning-fast JSON-based persistence
- 🔧 Configurable settings via config file

🛠️ **Advanced Features:**
- 📊 Statistics and analytics dashboard
- 🔔 Overdue todo highlighting
- 📁 Filter todos by priority, category, or status
- 💾 Atomic writes with automatic backups
- 🎭 Customizable themes
- ⚙️ Full configuration system

## Installation

### From Source

```bash
git clone https://github.com/pranav/todo-list-cli.git
cd todo-list-cli
cargo install --path .
```

Or build in debug mode:

```bash
cargo build
./target/debug/Todo-list-cli --help
```

## Quick Start

### Add a Todo
```bash
# Simple task
todo add "Buy groceries"

# With priority
todo add "Fix critical bug" --priority High

# With due date
todo add "Project deadline" --due 2025-12-31

# With category
todo add "Read documentation" --category Learning

# With tags
todo add "Research topic" --tag important --tag work
```

### List Todos
```bash
# Show active todos
todo list

# Show all todos (including completed)
todo list --all

# Show only completed todos
todo list --completed

# Sort by priority or date
todo list --sort priority --order desc
```

### Manage Todos
```bash
# Mark as complete
todo complete 1 2 3

# Edit a todo
todo edit 1 --text "New task text" --priority Medium

# Remove todos
todo remove 1 2 --force

# Search todos
todo search "Rust"
```

### Filter and Stats
```bash
# Filter by priority
todo filter --priority High

# Filter by category
todo filter --category Learning

# Show only overdue todos
todo filter --overdue

# View statistics
todo stats

# Today's todos
todo stats --today

# Upcoming (next 7 days)
todo stats --upcoming
```

### Configuration
```bash
# Show all settings
todo config show

# Get a specific setting
todo config get default_priority

# Update a setting
todo config set theme dark
todo config set default_category Personal

# Reset to defaults
todo config reset
```

## Configuration

The config file is located at `~/.config/todo-cli/config.toml` (created automatically on first run).

### Default Configuration

```toml
[defaults]
priority = "Medium"
category = "General"
date_format = "%Y-%m-%d"
time_format = "%H:%M"

[storage]
auto_backup = true
backup_count = 5
pretty_json = true

[display]
theme = "auto"
show_timestamps = false
show_category = true
show_tags = true
highlight_overdue = true

[behavior]
confirm_delete = true
enable_undo = false
auto_complete_threshold = 7
```

### Available Config Options

**Defaults:**
- `default_priority` - Default priority for new todos (Low, Medium, High)
- `default_category` - Default category for new todos
- `date_format` - Date format string (e.g., "%Y-%m-%d")
- `time_format` - Time format string (e.g., "%H:%M")

**Storage:**
- `auto_backup` - Automatically backup todos before writing
- `backup_count` - Number of backups to keep
- `pretty_json` - Pretty-print JSON files

**Display:**
- `theme` - Color theme (auto, light, dark)
- `show_timestamps` - Show creation/update times
- `show_category` - Show category in list view
- `show_tags` - Show tags in list view
- `highlight_overdue` - Highlight overdue todos in red

**Behavior:**
- `confirm_delete` - Require confirmation before deleting
- `enable_undo` - Enable undo functionality (experimental)
- `auto_complete_threshold` - Auto-archive completed todos after N days

## Data Storage

Todos are stored in `~/.local/share/todo-cli/todos.json` in JSON format. Each backup creates a `.bak` file.

Example stored todo:

```json
[
  {
    "id": 1,
    "text": "Learn Rust",
    "priority": "High",
    "due_date": "2025-12-31T00:00:00Z",
    "category": "Learning",
    "completed": false,
    "tags": ["programming", "important"],
    "created_at": "2025-01-22T10:30:00Z",
    "updated_at": "2025-01-22T10:30:00Z",
    "completed_at": null
  }
]
```

## Commands Reference

### Add Command
```
todo add <TEXT>
  --priority <PRIORITY>   Set priority (Low, Medium, High)
  --due <DATE>           Due date (YYYY-MM-DD or DD-MM-YYYY)
  --category <CATEGORY>  Assign category
  --tag <TAG>            Add tags (can use multiple times)
```

### List Command
```
todo list
  --all                  Include completed todos
  --completed            Show only completed todos
  --sort <FIELD>         Sort by id, priority, due_date, created_at
  --order <ORDER>        asc or desc
```

### Complete Command
```
todo complete <ID...>   Mark todos as done
```

### Remove Command
```
todo remove <ID...>
  --force               Delete without confirmation
```

### Edit Command
```
todo edit <ID>
  --text <TEXT>        New todo text
  --priority <P>       New priority
  --due <DATE>         New due date
  --category <CAT>     New category
```

### Search Command
```
todo search <QUERY>
  --in <FIELD>        Search specific field
```

### Filter Command
```
todo filter
  --priority <P>      Filter by priority
  --category <CAT>    Filter by category
  --overdue           Show only overdue todos
```

### Stats Command
```
todo stats              Show general statistics
  --today              Show today's todos
  --upcoming           Show next 7 days
```

### Config Command
```
todo config show                 Show all settings
todo config get <KEY>            Get a setting
todo config set <KEY> <VALUE>    Set a setting
todo config reset                Reset to defaults
```

## Architecture

The project is organized into modular components:

```
src/
├── main.rs                  # Entry point and command dispatcher
├── models/                  # Data structures
│   ├── todo.rs             # Todo struct and methods
│   ├── priority.rs         # Priority enum
│   └── config.rs           # Configuration structures
├── storage/                # Data persistence
│   ├── manager.rs          # TodoManager (CRUD operations)
│   ├── persistence.rs      # File I/O
│   └── validation.rs       # Input validation
├── commands/               # Command implementations
│   ├── add.rs             # Add command
│   ├── list.rs            # List command
│   ├── complete.rs        # Mark complete
│   ├── remove.rs          # Remove command
│   ├── edit.rs            # Edit command
│   ├── search.rs          # Search functionality
│   ├── filter.rs          # Filter functionality
│   └── stats.rs           # Statistics
├── formatting/            # Output formatting
│   ├── display.rs         # Table/list rendering
│   └── colors.rs          # Color definitions
├── config/                # Configuration management
│   └── loader.rs          # Load/save config
├── utils/                 # Utilities
│   ├── errors.rs          # Error types
│   └── date_parser.rs     # Date parsing
└── cli/                   # CLI interface
    └── parser.rs          # Argument parsing (clap)
```

## Dependencies

- **clap** - Command-line argument parsing
- **serde** / **serde_json** - Serialization/deserialization
- **chrono** - Date and time handling
- **colored** - Terminal colors
- **toml** - Configuration file parsing
- **dirs** - Cross-platform directory paths
- **anyhow** - Error handling

## Performance

- ⚡ In-memory storage with fast JSON serialization
- ⚡ O(1) todo lookup by ID
- ⚡ Supports 1000+ todos without performance degradation
- ⚡ Atomic writes prevent data corruption

## Future Enhancements

- 🔄 Recurring todos (daily, weekly, monthly)
- 📱 Cloud sync capability
- 🌐 Web interface
- 📊 Advanced analytics
- 🔗 Task dependencies
- ⏱️ Time tracking
- 📧 Email notifications
- 🔌 Plugin system

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

MIT License - see LICENSE file for details

## Author

Created with ❤️ in Rust

---

**Want to learn more about Rust?** This project is great for learning Rust fundamentals including:
- Module organization
- Error handling with `anyhow` and custom types
- Serde serialization
- CLI application design with `clap`
- File I/O and atomic operations
- DateTime handling
- String manipulation and formatting

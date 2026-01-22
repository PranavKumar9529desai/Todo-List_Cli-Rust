mod cli;
mod commands;
mod config;
mod formatting;
mod models;
mod storage;
mod utils;

use clap::Parser;
use cli::parser::{CliArgs, Commands, ConfigAction};
use commands::*;
use config::loader::{get_todos_path, load_config, save_config};
use storage::{load_todos, save_todos, TodoManager};

fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();
    let app_config = load_config()?;

    let todos_path = get_todos_path()?;
    let todos = load_todos(&todos_path)?;
    let mut manager = TodoManager::new(todos_path.clone(), todos);

    match args.command {
        None => {
            // Default: list active todos
            execute_list(&manager, false, false, None, None);
        }

        Some(Commands::Add { text, priority, due, category, tag }) => {
            execute_add(&mut manager, text, priority, due, category, tag);
            save_todos(&todos_path, manager.get_todos(), app_config.storage.pretty_json)?;
        }

        Some(Commands::List { all, completed, sort, order }) => {
            execute_list(&manager, all, completed, sort, order);
        }

        Some(Commands::Complete { ids }) => {
            execute_complete(&mut manager, ids);
            save_todos(&todos_path, manager.get_todos(), app_config.storage.pretty_json)?;
        }

        Some(Commands::Remove { ids, force }) => {
            execute_remove(&mut manager, ids, force);
            save_todos(&todos_path, manager.get_todos(), app_config.storage.pretty_json)?;
        }

        Some(Commands::Edit { id, text, priority, due, category }) => {
            execute_edit(&mut manager, id, text, priority, due, category);
            save_todos(&todos_path, manager.get_todos(), app_config.storage.pretty_json)?;
        }

        Some(Commands::Search { query, r#in }) => {
            execute_search(&manager, query, r#in);
        }

        Some(Commands::Filter { .. }) => {
            println!("Filter command coming soon!");
        }

        Some(Commands::Stats { .. }) => {
            println!("Stats command coming soon!");
        }

        Some(Commands::Config { action }) => {
            match action {
                ConfigAction::Show => {
                    println!("{:#?}", app_config);
                }
                ConfigAction::Get { key } => {
                    println!("Get config: {}", key);
                }
                ConfigAction::Set { key, value } => {
                    println!("Set {} = {}", key, value);
                }
                ConfigAction::Reset => {
                    let default_config = models::AppConfig::default();
                    save_config(&default_config)?;
                    println!("✓ Config reset to defaults");
                }
            }
        }
    }

    Ok(())
}

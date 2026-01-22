use crate::models::Priority;
use crate::storage::TodoManager;
use chrono::{Utc, Duration};
use colored::Colorize;

pub fn execute_stats(manager: &TodoManager, today: bool, upcoming: bool) {
    if today {
        show_today_stats(manager);
    } else if upcoming {
        show_upcoming_stats(manager);
    } else {
        show_general_stats(manager);
    }
}

fn show_general_stats(manager: &TodoManager) {
    let todos = manager.get_todos();
    let active = todos.iter().filter(|t| !t.completed).count();
    let completed = todos.iter().filter(|t| t.completed).count();
    let overdue = todos.iter().filter(|t| t.is_overdue()).count();

    let high = todos.iter().filter(|t| t.priority == Priority::High).count();
    let medium = todos.iter().filter(|t| t.priority == Priority::Medium).count();
    let low = todos.iter().filter(|t| t.priority == Priority::Low).count();

    println!("{}", "=== Todo Statistics ===".bold());
    println!("\nStatus:");
    println!("  {} Active", active);
    println!("  {} Completed", completed);
    println!("  {} Overdue", overdue.to_string().red());

    println!("\nPriority Breakdown:");
    println!("  {} High", high.to_string().red());
    println!("  {} Medium", medium.to_string().yellow());
    println!("  {} Low", low.to_string().green());

    let total = todos.len();
    if total > 0 {
        let completion_rate = (completed as f32 / total as f32 * 100.0) as u32;
        println!("\nCompletion Rate: {}%", completion_rate);
    }
}

fn show_today_stats(manager: &TodoManager) {
    let now = Utc::now();
    let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap();
    let today_start = chrono::DateTime::<Utc>::from_naive_utc_and_offset(today_start, Utc);
    let today_end = today_start + Duration::days(1);

    let todos: Vec<_> = manager
        .get_todos()
        .iter()
        .filter(|t| {
            if let Some(due_date) = t.due_date {
                due_date >= today_start && due_date < today_end
            } else {
                false
            }
        })
        .collect();

    println!("{}", "=== Today's Todos ===".bold());
    if todos.is_empty() {
        println!("No todos due today!");
    } else {
        println!("You have {} todos due today:\n", todos.len());
        for todo in todos {
            println!("  - {} ({})", todo.text, todo.priority);
        }
    }
}

fn show_upcoming_stats(manager: &TodoManager) {
    let now = Utc::now();
    let upcoming_end = now + Duration::days(7);

    let todos: Vec<_> = manager
        .get_todos()
        .iter()
        .filter(|t| {
            if let Some(due_date) = t.due_date {
                due_date >= now && due_date <= upcoming_end && !t.completed
            } else {
                false
            }
        })
        .collect();

    println!("{}", "=== Upcoming (Next 7 Days) ===".bold());
    if todos.is_empty() {
        println!("No todos scheduled for the next 7 days!");
    } else {
        println!("You have {} todos coming up:\n", todos.len());
        for todo in todos {
            if let Some(due_date) = todo.due_date {
                println!(
                    "  - {} (Due: {}) [{}]",
                    todo.text,
                    due_date.format("%Y-%m-%d"),
                    todo.priority
                );
            }
        }
    }
}

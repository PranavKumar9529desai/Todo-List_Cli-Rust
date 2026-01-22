use colored::Colorize;
use crate::models::{Todo, Priority};
use chrono::Utc;

pub fn format_todos(todos: &[Todo]) -> String {
    if todos.is_empty() {
        return "No todos yet.".to_string();
    }

    let mut output = String::new();
    output.push_str(&format!(
        "{:<5} {:<50} {:<12} {:<12} {:<15}\n",
        "ID", "Task", "Priority", "Status", "Due Date"
    ));
    output.push_str(&"-".repeat(95));
    output.push('\n');

    for todo in todos {
        let status = if todo.completed { "✓ Done" } else { "○ Pending" };
        let due_date = if let Some(date) = todo.due_date {
            date.format("%Y-%m-%d").to_string()
        } else {
            "-".to_string()
        };

        let priority_str = match todo.priority {
            Priority::High => format!("{}", "High".red()),
            Priority::Medium => format!("{}", "Medium".yellow()),
            Priority::Low => format!("{}", "Low".green()),
        };

        let task_text = if todo.text.len() > 50 {
            format!("{}...", &todo.text[..47])
        } else {
            todo.text.clone()
        };

        let status_str = if todo.completed {
            format!("{}", status.green())
        } else if todo.is_overdue() {
            format!("{}", status.red())
        } else {
            format!("{}", status.white())
        };

        output.push_str(&format!(
            "{:<5} {:<50} {:<12} {:<12} {:<15}\n",
            todo.id, task_text, priority_str, status_str, due_date
        ));
    }

    output
}

pub fn format_todo_detail(todo: &Todo) -> String {
    let mut output = String::new();
    output.push_str(&format!("ID:       {}\n", todo.id));
    output.push_str(&format!("Task:     {}\n", todo.text));
    output.push_str(&format!("Priority: {}\n", todo.priority));
    output.push_str(&format!("Category: {}\n", todo.category));
    output.push_str(&format!("Status:   {}\n", if todo.completed { "Completed" } else { "Pending" }));
    
    if let Some(date) = todo.due_date {
        output.push_str(&format!("Due Date: {}\n", date.format("%Y-%m-%d %H:%M")));
    }
    
    if !todo.tags.is_empty() {
        output.push_str(&format!("Tags:     {}\n", todo.tags.join(", ")));
    }

    output.push_str(&format!("Created:  {}\n", todo.created_at.format("%Y-%m-%d %H:%M")));
    output.push_str(&format!("Updated:  {}\n", todo.updated_at.format("%Y-%m-%d %H:%M")));

    output
}

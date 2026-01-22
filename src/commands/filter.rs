use crate::formatting::display::format_todos;
use crate::models::Priority;
use crate::storage::TodoManager;

pub fn execute_filter(
    manager: &TodoManager,
    priority: Option<String>,
    category: Option<String>,
    overdue: bool,
) {
    let mut results: Vec<_> = manager.get_todos().iter().cloned().collect();

    if overdue {
        results.retain(|t| t.is_overdue());
    }

    if let Some(priority_str) = priority {
        if let Some(p) = Priority::from_str(&priority_str) {
            results.retain(|t| t.priority == p);
        }
    }

    if let Some(cat) = category {
        results.retain(|t| t.category == cat);
    }

    if results.is_empty() {
        println!("No todos match the filter criteria.");
        return;
    }

    println!("Found {} matching todos:\n", results.len());
    println!("{}", format_todos(&results));
}

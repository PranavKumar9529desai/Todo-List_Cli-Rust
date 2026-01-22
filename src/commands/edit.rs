use crate::models::Priority;
use crate::storage::TodoManager;
use crate::utils::date_parser;
use chrono::Utc;

pub fn execute_edit(
    manager: &mut TodoManager,
    id: u32,
    text: Option<String>,
    priority: Option<String>,
    due: Option<String>,
    category: Option<String>,
) {
    if let Some(todo) = manager.find_by_id_mut(id) {
        if let Some(new_text) = text {
            todo.text = new_text;
        }

        if let Some(priority_str) = priority {
            if let Some(p) = Priority::from_str(&priority_str) {
                todo.priority = p;
            }
        }

        if let Some(due_str) = due {
            if let Some(date) = date_parser::parse_date(&due_str) {
                todo.due_date = Some(date);
            }
        }

        if let Some(cat) = category {
            todo.category = cat;
        }

        todo.updated_at = Utc::now();
        println!("✓ Todo {} updated successfully", id);
    } else {
        println!("✗ Todo {} not found", id);
    }
}

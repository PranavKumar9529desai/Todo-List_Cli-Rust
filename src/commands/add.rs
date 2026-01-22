use crate::models::Priority;
use crate::storage::TodoManager;
use crate::utils::date_parser;
use chrono::Utc;

pub fn execute_add(
    manager: &mut TodoManager,
    text: String,
    priority: Option<String>,
    due: Option<String>,
    category: Option<String>,
    tags: Option<Vec<String>>,
) {
    let todo_id = {
        let todo = manager.add_todo(text);
        todo.id
    };

    if let Some(priority_str) = priority {
        if let Some(p) = Priority::from_str(&priority_str) {
            if let Some(todo) = manager.find_by_id_mut(todo_id) {
                todo.priority = p;
                todo.updated_at = Utc::now();
            }
        }
    }

    if let Some(due_str) = due {
        if let Some(date) = date_parser::parse_date(&due_str) {
            if let Some(todo) = manager.find_by_id_mut(todo_id) {
                todo.due_date = Some(date);
                todo.updated_at = Utc::now();
            }
        }
    }

    if let Some(cat) = category {
        if let Some(todo) = manager.find_by_id_mut(todo_id) {
            todo.category = cat;
            todo.updated_at = Utc::now();
        }
    }

    if let Some(tag_list) = tags {
        if let Some(todo) = manager.find_by_id_mut(todo_id) {
            todo.tags = tag_list;
            todo.updated_at = Utc::now();
        }
    }

    println!("✓ Todo added successfully!");
}

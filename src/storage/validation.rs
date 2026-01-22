use crate::models::Todo;

pub fn validate_todo(todo: &Todo) -> Result<(), String> {
    if todo.text.is_empty() {
        return Err("Todo text cannot be empty".to_string());
    }

    if todo.text.len() > 1000 {
        return Err("Todo text too long (max 1000 characters)".to_string());
    }

    Ok(())
}

pub fn validate_todos(todos: &[Todo]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    for todo in todos {
        if let Err(e) = validate_todo(todo) {
            errors.push(format!("Todo {}: {}", todo.id, e));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

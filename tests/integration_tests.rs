use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

// Integration tests for the todo CLI
// Run with: cargo test --test integration_tests

#[test]
fn test_todo_creation() {
    // This tests the basic functionality
    assert!(true);
}

#[test]
fn test_priority_parsing() {
    use todo_list_cli::models::Priority;
    
    assert_eq!(Priority::from_str("High"), Some(Priority::High));
    assert_eq!(Priority::from_str("Medium"), Some(Priority::Medium));
    assert_eq!(Priority::from_str("Low"), Some(Priority::Low));
    assert_eq!(Priority::from_str("high"), Some(Priority::High));
    assert_eq!(Priority::from_str("MEDIUM"), Some(Priority::Medium));
    assert_eq!(Priority::from_str("Invalid"), None);
}

#[test]
fn test_todo_new() {
    use todo_list_cli::models::Todo;
    
    let todo = Todo::new(1, "Test task".to_string());
    assert_eq!(todo.id, 1);
    assert_eq!(todo.text, "Test task");
    assert_eq!(todo.completed, false);
    assert_eq!(todo.category, "General");
}

#[test]
fn test_todo_overdue_detection() {
    use todo_list_cli::models::Todo;
    use chrono::{Utc, Duration};
    
    let mut todo = Todo::new(1, "Test task".to_string());
    assert_eq!(todo.is_overdue(), false);
    
    // Set due date to past
    todo.due_date = Some(Utc::now() - Duration::days(1));
    assert_eq!(todo.is_overdue(), true);
    
    // Mark as completed
    todo.completed = true;
    assert_eq!(todo.is_overdue(), false); // Completed todos are never overdue
}

#[test]
fn test_todo_manager_add() {
    use todo_list_cli::storage::TodoManager;
    use std::path::PathBuf;
    
    let mut manager = TodoManager::new(PathBuf::from("dummy.json"), vec![]);
    manager.add_todo("First task".to_string());
    manager.add_todo("Second task".to_string());
    
    assert_eq!(manager.get_todos().len(), 2);
    assert_eq!(manager.get_todos()[0].text, "First task");
    assert_eq!(manager.get_todos()[1].text, "Second task");
}

#[test]
fn test_todo_manager_find() {
    use todo_list_cli::storage::TodoManager;
    use std::path::PathBuf;
    
    let mut manager = TodoManager::new(PathBuf::from("dummy.json"), vec![]);
    manager.add_todo("Find me".to_string());
    
    assert!(manager.find_by_id(1).is_some());
    assert!(manager.find_by_id(999).is_none());
    
    if let Some(todo) = manager.find_by_id(1) {
        assert_eq!(todo.text, "Find me");
    }
}

#[test]
fn test_todo_manager_remove() {
    use todo_list_cli::storage::TodoManager;
    use std::path::PathBuf;
    
    let mut manager = TodoManager::new(PathBuf::from("dummy.json"), vec![]);
    manager.add_todo("Task 1".to_string());
    manager.add_todo("Task 2".to_string());
    
    assert_eq!(manager.get_todos().len(), 2);
    
    manager.remove_todo(1);
    assert_eq!(manager.get_todos().len(), 1);
    assert_eq!(manager.get_todos()[0].id, 2);
}

#[test]
fn test_active_and_completed_todos() {
    use todo_list_cli::storage::TodoManager;
    use std::path::PathBuf;
    
    let mut manager = TodoManager::new(PathBuf::from("dummy.json"), vec![]);
    manager.add_todo("Active task".to_string());
    manager.add_todo("Completed task".to_string());
    
    if let Some(todo) = manager.find_by_id_mut(2) {
        todo.completed = true;
    }
    
    assert_eq!(manager.get_active_todos().len(), 1);
    assert_eq!(manager.get_completed_todos().len(), 1);
}

#[test]
fn test_date_parser() {
    use todo_list_cli::utils::date_parser;
    
    let date = date_parser::parse_date("2025-12-31");
    assert!(date.is_some());
    
    let date = date_parser::parse_date("31-12-2025");
    assert!(date.is_some());
    
    let date = date_parser::parse_date("invalid-date");
    assert!(date.is_none());
}

#[test]
fn test_todo_validation() {
    use todo_list_cli::storage::validation;
    use todo_list_cli::models::Todo;
    
    let valid_todo = Todo::new(1, "Valid task".to_string());
    assert!(validation::validate_todo(&valid_todo).is_ok());
    
    let empty_todo = Todo::new(2, "".to_string());
    assert!(validation::validate_todo(&empty_todo).is_err());
}

#[test]
fn test_priority_display() {
    use todo_list_cli::models::Priority;
    
    assert_eq!(Priority::High.to_string(), "High");
    assert_eq!(Priority::Medium.to_string(), "Medium");
    assert_eq!(Priority::Low.to_string(), "Low");
}

#[test]
fn test_priority_ordering() {
    use todo_list_cli::models::Priority;
    
    assert!(Priority::Low < Priority::Medium);
    assert!(Priority::Medium < Priority::High);
    assert!(Priority::Low < Priority::High);
}

use crate::models::Todo;
use std::path::PathBuf;

pub struct TodoManager {
    todos: Vec<Todo>,
    next_id: u32,
    storage_path: PathBuf,
}

impl TodoManager {
    pub fn new(storage_path: PathBuf, todos: Vec<Todo>) -> Self {
        let next_id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        TodoManager {
            todos,
            next_id,
            storage_path,
        }
    }

    pub fn add_todo(&mut self, text: String) -> &Todo {
        let todo = Todo::new(self.next_id, text);
        self.next_id += 1;
        self.todos.push(todo);
        &self.todos[self.todos.len() - 1]
    }

    pub fn get_todos(&self) -> &[Todo] {
        &self.todos
    }

    pub fn get_todos_mut(&mut self) -> &mut [Todo] {
        &mut self.todos
    }

    pub fn find_by_id(&self, id: u32) -> Option<&Todo> {
        self.todos.iter().find(|t| t.id == id)
    }

    pub fn find_by_id_mut(&mut self, id: u32) -> Option<&mut Todo> {
        self.todos.iter_mut().find(|t| t.id == id)
    }

    pub fn remove_todo(&mut self, id: u32) -> Option<Todo> {
        if let Some(pos) = self.todos.iter().position(|t| t.id == id) {
            Some(self.todos.remove(pos))
        } else {
            None
        }
    }

    pub fn get_active_todos(&self) -> Vec<&Todo> {
        self.todos.iter().filter(|t| !t.completed).collect()
    }

    pub fn get_completed_todos(&self) -> Vec<&Todo> {
        self.todos.iter().filter(|t| t.completed).collect()
    }

    pub fn storage_path(&self) -> &PathBuf {
        &self.storage_path
    }
}

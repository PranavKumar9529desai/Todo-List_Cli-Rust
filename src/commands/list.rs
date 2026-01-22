use crate::formatting::display::format_todos;
use crate::storage::TodoManager;

pub fn execute_list(
    manager: &TodoManager,
    show_all: bool,
    show_completed: bool,
    _sort: Option<String>,
    _order: Option<String>,
) {
    let todos: Vec<_> = if show_completed {
        manager.get_completed_todos()
    } else if show_all {
        manager.get_todos().iter().collect()
    } else {
        manager.get_active_todos()
    };

    if todos.is_empty() {
        println!("No todos to display.");
        return;
    }

    let todos_owned: Vec<_> = todos.into_iter().cloned().collect();
    println!("{}", format_todos(&todos_owned));
}

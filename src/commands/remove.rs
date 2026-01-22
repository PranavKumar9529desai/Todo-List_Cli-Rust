use crate::storage::TodoManager;

pub fn execute_remove(manager: &mut TodoManager, ids: Vec<u32>, force: bool) {
    if ids.is_empty() {
        println!("No todo IDs provided.");
        return;
    }

    let mut removed_count = 0;
    let ids_len = ids.len();

    for id in ids {
        if !force {
            if let Some(todo) = manager.find_by_id(id) {
                println!("Remove: {}?", todo.text);
                // In a real CLI, would prompt for confirmation
                // For now, we'll auto-confirm for testing
            }
        }

        if manager.remove_todo(id).is_some() {
            removed_count += 1;
            println!("✓ Removed todo {}", id);
        } else {
            println!("✗ Todo {} not found", id);
        }
    }

    if removed_count > 0 {
        println!("\n✓ {}/{} todos removed", removed_count, ids_len);
    }
}

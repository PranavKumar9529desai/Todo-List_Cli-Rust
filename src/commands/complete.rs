use crate::storage::TodoManager;
use chrono::Utc;

pub fn execute_complete(manager: &mut TodoManager, ids: Vec<u32>) {
    if ids.is_empty() {
        println!("No todo IDs provided.");
        return;
    }

    let mut completed_count = 0;
    let ids_len = ids.len();
    
    for id in ids {
        if let Some(todo) = manager.find_by_id_mut(id) {
            todo.completed = true;
            todo.completed_at = Some(Utc::now());
            todo.updated_at = Utc::now();
            completed_count += 1;
            println!("✓ Marked todo {} as completed", id);
        } else {
            println!("✗ Todo {} not found", id);
        }
    }

    if completed_count > 0 {
        println!("\n✓ {}/{} todos completed", completed_count, ids_len);
    }
}

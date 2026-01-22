use crate::formatting::display::format_todos;
use crate::storage::TodoManager;

pub fn execute_search(manager: &TodoManager, query: String, _in_field: Option<String>) {
    let query_lower = query.to_lowercase();
    let results: Vec<_> = manager
        .get_todos()
        .iter()
        .filter(|t| t.text.to_lowercase().contains(&query_lower) || t.tags.iter().any(|tag| tag.to_lowercase().contains(&query_lower)))
        .cloned()
        .collect();

    if results.is_empty() {
        println!("No todos match the search query.");
        return;
    }

    println!("Found {} matching todos:\n", results.len());
    println!("{}", format_todos(&results));
}

use crate::todo::core::{TodoItem, TodoItemFilter};

pub fn list_todos(todos: &Vec<TodoItem>, title: Option<String>, content: Option<String>) {
    let mut filter = TodoItemFilter::new();
    if let Some(title) = title {
        filter.set_title(title.clone());
    }
    if let Some(content) = content {
        filter.set_content(content.clone())
    }

    filter.filter(todos);
}

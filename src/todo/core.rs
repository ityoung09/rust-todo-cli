use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json;

#[allow(dead_code)]
pub trait Serializer
where
    Self: Sized + Serialize + for<'a> Deserialize<'a>,
{
    fn serialize(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    fn deserialize<S: Into<String>>(s: S) -> Self {
        serde_json::from_str(&s.into()).unwrap()
    }
}

impl Serializer for TodoItem {}

#[derive(Deserialize, Serialize)]
pub struct TodoItem {
    pub title: String,
    pub content: String,
}
#[allow(dead_code)]
impl TodoItem {
    pub fn new(title: &str, content: &str) -> Self {
        create_todo_item(title, content)
    }
}

pub struct TodoItemFilter {
    pub title: Option<String>,
    pub content: Option<String>,
}

impl TodoItemFilter {
    pub fn new() -> Self {
        Self {
            title: Option::None,
            content: Option::None,
        }
    }

    pub fn set_title<T: Into<String>>(&mut self, title: T) {
        self.title = Some(title.into());
    }

    pub fn set_content<T: Into<String>>(&mut self, content: T) {
        self.content = Some(content.into());
    }

    pub fn filter(&self, list: &Vec<TodoItem>) {
        let mut filtered_list = Vec::<&TodoItem>::new();
        if self.title.is_none() && self.content.is_none() {
            for item in list {
                filtered_list.push(item);
            }
        } else {
            for item in list {
                let mut flag = (false, false);
                flag.0 = match &self.title {
                    Some(title) => item.title.contains(title),
                    _ => true,
                };
                flag.1 = if let Some(content) = &self.content {
                    item.content.contains(content)
                } else {
                    true
                };
                if flag.0 && flag.1 {
                    filtered_list.push(item);
                }
            }
        }
        for item in filtered_list {
            println!("todo title: {}, content: {}", item.title, item.content);
        }
    }
}

pub fn create_todo_item(title: &str, content: &str) -> TodoItem {
    TodoItem {
        title: title.to_string(),
        content: content.to_string(),
    }
}

#[derive(Debug, Clone, Subcommand)]
pub enum TodoCommand {
    Create {
        #[arg(short, long)]
        title: Option<String>,
        #[arg(short, long)]
        content: Option<String>,
    },
    List {
        #[arg(short, long)]
        title: Option<String>,
        #[arg(short, long)]
        content: Option<String>,
    },
}

// ============================= 测试模块 =============================
#[cfg(test)]
mod tests {
    use super::{Serializer, TodoItem};

    #[test]
    fn test_todo_item_creation() {
        let item = TodoItem::new("title", "content");
        assert_eq!(item.title, "title");
        assert_eq!(item.content, "content");
    }

    #[test]
    fn test_serialization_round_trip() {
        let original = TodoItem::new("test", "content");
        let serialized = original.serialize();
        let deserialized = TodoItem::deserialize(serialized);

        assert_eq!(original.title, deserialized.title);
        assert_eq!(original.content, deserialized.content);
    }
}

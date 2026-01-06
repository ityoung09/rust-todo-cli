use crate::todo::core::TodoItem;
pub fn create_todo(title: Option<String>, content: Option<String>) -> TodoItem {
    let mut f_title = String::new();
    let mut f_content = String::new();
    // if let 简化语法糖
    if let Some(arg_title) = title
        && !arg_title.is_empty()
    {
        f_title = arg_title.clone();
    }
    if let Some(arg_content) = content
        && !arg_content.is_empty()
    {
        f_content = arg_content.clone();
    }
    loop {
        if f_title.is_empty() {
            println!("Please input todo title");
            let mut title = String::new();
            std::io::stdin()
                .read_line(&mut title)
                .expect("Failed to read title");
            if title.is_empty() {
                println!("title can't be empty");
                continue;
            }
            f_title = title.trim().to_string();
        } else if f_content.is_empty() {
            println!("Please input todo content");
            let mut content = String::new();
            std::io::stdin()
                .read_line(&mut content)
                .expect("Failed to read content");
            if content.is_empty() {
                println!("content can't be empty");
                continue;
            }
            f_content = content.trim().to_string();
        } else {
            println!("title:   [{}]", f_title);
            println!("content: [{}]", f_content);
            println!("Are you sure to create this todo? (y/n)");
            let mut are_you_ok = String::new();
            std::io::stdin()
                .read_line(&mut are_you_ok)
                .expect("Failed to read areYouOk");
            if are_you_ok.trim() == "y" {
                break;
            }
        }
    }
    println!("create todo title: {}, content: {}", f_title, f_content);
    TodoItem::new(&f_title, &f_content)
}

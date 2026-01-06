use crate::todo::core::TodoCommand;
use crate::todo::storage::{read_todo_list, save_todo_list};
use clap::Parser;
mod todo;

#[derive(Debug, Parser)]
#[command(version, about, long_about = "Todo Cli")]
struct Program {
    #[command(subcommand)]
    pub command: TodoCommand,
}

fn main() {
    let args = Program::parse();
    let save_file = "todo.json";
    let mut todos = read_todo_list(save_file);
    match args.command {
        TodoCommand::Create { title, content } => {
            let item = todo::create::create_todo(title, content);
            todos.push(item);
            if let Err(error) = save_todo_list(save_file, &todos) {
                eprintln!("{}", error);
            }
        }
        TodoCommand::List { title, content } => {
            todo::list::list_todos(&todos, title, content);
        }
    }
}

mod storage;
mod todo;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use storage::Storage;
use todo::TodoManager;
use uuid::Uuid;

/// A simple CLI application for managing todo items with file-based persistence.
#[derive(Parser)]
#[command(name = "todo", version, author, about = "A simple CLI TODO application")]
struct Cli {
    /// Path to the JSON file used for storing todos.
    #[arg(short, long, default_value = "todos.json")]
    file: PathBuf,

    /// Subcommand to execute.
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new todo item.
    Add {
        /// Title of the todo item.
        title: String,
        /// Optional description of the todo item.
        #[arg(short, long, default_value = "")]
        description: String,
    },
    /// List all todo items.
    List {
        /// Only show pending (uncompleted) todos.
        #[arg(short, long)]
        pending: bool,
    },
    /// Mark a todo item as completed.
    Complete {
        /// UUID of the todo item to complete.
        id: Uuid,
    },
    /// Delete a todo item.
    Delete {
        /// UUID of the todo item to delete.
        id: Uuid,
    },
    /// Show details of a specific todo item.
    Show {
        /// UUID of the todo item to display.
        id: Uuid,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let storage = Storage::new(cli.file.to_string_lossy().to_string());
    let mut manager = storage.load()?;

    match cli.command {
        Commands::Add { title, description } => {
            let todo = manager.add(title, description);
            println!("Added todo: {} ({})", todo.title, todo.id);
            storage.save(&manager)?;
        }
        Commands::List { pending } => {
            let todos = manager.list(pending);
            if todos.is_empty() {
                println!("No todos found.");
            } else {
                for todo in todos {
                    let status = if todo.completed { '✓' } else { ' ' };
                    println!("[{}] {} — {}", status, todo.id, todo.title);
                }
            }
        }
        Commands::Complete { id } => {
            match manager.complete(id) {
                Some(todo) => {
                    println!("Completed: {} ({})", todo.title, todo.id);
                    storage.save(&manager)?;
                }
                None => eprintln!("Todo with id '{}' not found.", id),
            }
        }
        Commands::Delete { id } => {
            match manager.delete(id) {
                Some(todo) => {
                    println!("Deleted: {} ({})", todo.title, todo.id);
                    storage.save(&manager)?;
                }
                None => eprintln!("Todo with id '{}' not found.", id),
            }
        }
        Commands::Show { id } => {
            match manager.get(id) {
                Some(todo) => {
                    println!("ID:          {}", todo.id);
                    println!("Title:       {}", todo.title);
                    println!("Description: {}", todo.description);
                    println!("Completed:   {}", todo.completed);
                    println!("Created:     {}", todo.created_at);
                    if let Some(completed_at) = todo.completed_at {
                        println!("Completed at: {}", completed_at);
                    }
                }
                None => eprintln!("Todo with id '{}' not found.", id),
            }
        }
    }

    Ok(())
}

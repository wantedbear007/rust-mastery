use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents a single todo item with all metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    /// Unique identifier for the todo item.
    pub id: Uuid,
    /// Short title describing the task.
    pub title: String,
    /// Optional longer description.
    pub description: String,
    /// Whether the task has been completed.
    pub completed: bool,
    /// Timestamp when the todo was created.
    pub created_at: DateTime<Utc>,
    /// Timestamp when the todo was completed (None if not yet completed).
    pub completed_at: Option<DateTime<Utc>>,
}

impl Todo {
    /// Create a new todo item with the given title and optional description.
    /// Automatically generates a UUID and sets the creation timestamp.
    pub fn new(title: String, description: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            title,
            description,
            completed: false,
            created_at: Utc::now(),
            completed_at: None,
        }
    }

    /// Mark this todo as completed, recording the completion timestamp.
    pub fn complete(&mut self) {
        self.completed = true;
        self.completed_at = Some(Utc::now());
    }
}

/// Manages a collection of Todo items with typical CRUD operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoManager {
    /// All todo items currently being managed.
    pub todos: Vec<Todo>,
}

impl TodoManager {
    /// Create an empty todo manager.
    pub fn new() -> Self {
        Self { todos: Vec::new() }
    }

    /// Add a new todo item to the manager.
    pub fn add(&mut self, title: String, description: String) -> &Todo {
        let todo = Todo::new(title, description);
        self.todos.push(todo);
        self.todos.last().unwrap()
    }

    /// List all todos. If `only_pending` is true, only uncompleted todos are returned.
    pub fn list(&self, only_pending: bool) -> Vec<&Todo> {
        self.todos
            .iter()
            .filter(|t| !only_pending || !t.completed)
            .collect()
    }

    /// Mark a todo as completed by its UUID.
    pub fn complete(&mut self, id: Uuid) -> Option<&Todo> {
        let todo = self.todos.iter_mut().find(|t| t.id == id)?;
        todo.complete();
        Some(todo)
    }

    /// Delete a todo by its UUID. Returns the removed todo if found.
    pub fn delete(&mut self, id: Uuid) -> Option<Todo> {
        let idx = self.todos.iter().position(|t| t.id == id)?;
        Some(self.todos.remove(idx))
    }

    /// Get a single todo by its UUID.
    pub fn get(&self, id: Uuid) -> Option<&Todo> {
        self.todos.iter().find(|t| t.id == id)
    }
}

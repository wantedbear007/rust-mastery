use crate::todo::TodoManager;
use anyhow::{Context, Result};
use std::path::Path;

/// Handles persistence of TodoManager data to a JSON file.
pub struct Storage {
    /// Path to the JSON file used for persistence.
    file_path: String,
}

impl Storage {
    /// Create a new Storage instance pointing to the given file path.
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }

    /// Load the todo manager from the JSON file.
    /// Returns an empty TodoManager if the file does not exist.
    pub fn load(&self) -> Result<TodoManager> {
        let path = Path::new(&self.file_path);
        if !path.exists() {
            return Ok(TodoManager::new());
        }
        let content =
            std::fs::read_to_string(path).with_context(|| format!("Failed to read {}", self.file_path))?;
        let manager: TodoManager =
            serde_json::from_str(&content).with_context(|| format!("Failed to parse {}", self.file_path))?;
        Ok(manager)
    }

    /// Save the todo manager to the JSON file.
    pub fn save(&self, manager: &TodoManager) -> Result<()> {
        let content = serde_json::to_string_pretty(manager)
            .with_context(|| "Failed to serialize todos")?;
        std::fs::write(&self.file_path, &content)
            .with_context(|| format!("Failed to write {}", self.file_path))?;
        Ok(())
    }
}

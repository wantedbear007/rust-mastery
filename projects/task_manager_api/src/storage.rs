use crate::models::{Task, TaskStatus};
use dashmap::DashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Storage {
    tasks: Arc<DashMap<String, Task>>,
}

impl Storage {
    pub fn new() -> Self {
        Storage {
            tasks: Arc::new(DashMap::new()),
        }
    }

    pub fn list(&self) -> Vec<Task> {
        self.tasks.iter().map(|e| e.value().clone()).collect()
    }

    pub fn get(&self, id: &str) -> Option<Task> {
        self.tasks.get(id).map(|e| e.clone())
    }

    pub fn create(&self, task: Task) {
        self.tasks.insert(task.id.clone(), task);
    }

    pub fn update(
        &self,
        id: &str,
        title: Option<String>,
        description: Option<String>,
        status: Option<TaskStatus>,
    ) -> Option<Task> {
        self.tasks.get_mut(id).map(|mut entry| {
            let task = entry.value_mut();
            if let Some(title) = title {
                task.title = title;
            }
            if let Some(description) = description {
                task.description = description;
            }
            if let Some(status) = status {
                task.status = status;
            }
            task.updated_at = chrono::Utc::now();
            task.clone()
        })
    }

    pub fn delete(&self, id: &str) -> bool {
        self.tasks.remove(id).is_some()
    }
}

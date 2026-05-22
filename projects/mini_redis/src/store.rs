use dashmap::DashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Store {
    data: Arc<DashMap<String, String>>,
}

impl Store {
    pub fn new() -> Self {
        Store {
            data: Arc::new(DashMap::new()),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.data.get(key).map(|v| v.clone())
    }

    pub fn set(&self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn del(&self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }

    pub fn exists(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }
}

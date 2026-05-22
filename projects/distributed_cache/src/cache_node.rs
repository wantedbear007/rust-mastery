use dashmap::DashMap;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct CacheNode {
    pub id: String,
    pub address: String,
    data: Arc<DashMap<String, String>>,
}

impl CacheNode {
    pub fn new(id: String, address: String) -> Self {
        CacheNode {
            id,
            address,
            data: Arc::new(DashMap::new()),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.data.get(key).map(|v| v.clone())
    }

    pub fn set(&self, key: String, value: String) {
        self.data.insert(key, value);
    }

    pub fn delete(&self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }
}

impl std::hash::Hash for CacheNode {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl PartialEq for CacheNode {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for CacheNode {}

use crate::cache_node::CacheNode;
use crate::hash_ring::HashRing;

pub struct CacheClient {
    ring: HashRing<CacheNode>,
}

impl CacheClient {
    pub fn new(nodes: Vec<CacheNode>) -> Self {
        let ring = HashRing::new(nodes, 100);
        CacheClient { ring }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.ring.get_node(key).and_then(|node| node.get(key))
    }

    pub fn set(&self, key: String, value: String) {
        let nodes = self.ring.get_nodes(&key, 2);
        for node in nodes {
            node.set(key.clone(), value.clone());
        }
    }

    pub fn delete(&self, key: &str) -> bool {
        let mut deleted = false;
        if let Some(node) = self.ring.get_node(key) {
            deleted = node.delete(key);
        }
        deleted
    }
}

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};

#[derive(Clone)]
pub struct HashRing<T: Clone + Hash + Eq + Debug> {
    ring: BTreeMap<u64, T>,
    nodes: Vec<T>,
}

impl<T: Clone + Hash + Eq + Debug> HashRing<T> {
    pub fn new(nodes: Vec<T>, virtual_nodes: usize) -> Self {
        let mut ring = BTreeMap::new();
        for node in &nodes {
            for i in 0..virtual_nodes {
                let key = Self::hash(&format!("{:?}-{}", node, i));
                ring.insert(key, node.clone());
            }
        }
        HashRing { ring, nodes }
    }

    fn hash(s: &str) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        s.hash(&mut hasher);
        hasher.finish()
    }

    pub fn get_node(&self, key: &str) -> Option<&T> {
        if self.ring.is_empty() {
            return None;
        }
        let hash = Self::hash(key);
        let mut iter = self.ring.range(hash..);
        if let Some((_, node)) = iter.next() {
            Some(node)
        } else {
            self.ring.iter().next().map(|(_, node)| node)
        }
    }

    pub fn get_nodes(&self, key: &str, count: usize) -> Vec<&T> {
        let mut selected = Vec::new();
        if let Some(node) = self.get_node(key) {
            selected.push(node);
            for n in &self.nodes {
                if selected.len() >= count {
                    break;
                }
                if !selected.contains(&n) {
                    selected.push(n);
                }
            }
        }
        selected
    }
}

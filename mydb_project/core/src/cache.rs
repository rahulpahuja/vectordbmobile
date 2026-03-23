use std::collections::{HashMap, VecDeque};

pub struct LRUCache {
    cap: usize,
    map: HashMap<u64, Vec<u8>>,
    order: VecDeque<u64>,
}

impl LRUCache {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn get(&mut self, key: &u64) -> Option<Vec<u8>> {
        if let Some(v) = self.map.get(key) {
            self.order.retain(|k| k != key);
            self.order.push_back(*key);
            return Some(v.clone());
        }
        None
    }

    pub fn put(&mut self, key: u64, val: Vec<u8>) {
        if self.map.contains_key(&key) {
            self.order.retain(|k| k != &key);
        }

        self.map.insert(key, val);
        self.order.push_back(key);

        if self.map.len() > self.cap {
            if let Some(old) = self.order.pop_front() {
                self.map.remove(&old);
            }
        }
    }
}
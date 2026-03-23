use std::sync::Arc;
use crate::DB;

/// A shard = replication group
type Shard = Vec<Arc<DB>>;

pub struct Cluster {
    /// Each shard contains multiple replicas
    shards: Vec<Shard>,
}

impl Cluster {
    /// Create cluster with sharding + replication
    pub fn new(num_shards: usize, replicas: usize) -> Self {
        let mut shards = Vec::new();

        for s in 0..num_shards {
            let mut group = Vec::new();

            for r in 0..replicas {
                let path = format!("./data_s{}_r{}", s, r);
                group.push(Arc::new(DB::open(&path)));
            }

            shards.push(group);
        }

        Self { shards }
    }

    /// Hash-based sharding
    fn shard(&self, key: u64) -> usize {
        (key as usize) % self.shards.len()
    }

    /// Write with replication
    pub fn put(&self, key: u64, value: Vec<u8>) {
        let shard_idx = self.shard(key);
        let shard = &self.shards[shard_idx];

        // 🔥 Leader = index 0 (for now)
        shard[0].put(key, value.clone());

        // 🔥 Replicate to followers
        for replica in &shard[1..] {
            replica.put(key, value.clone());
        }
    }

    /// Read (from leader)
    pub fn get(&self, key: u64) -> Option<Vec<u8>> {
        let shard_idx = self.shard(key);
        let shard = &self.shards[shard_idx];

        // try leader first
        if let Some(v) = shard[0].get(key) {
            return Some(v);
        }

        // fallback to replicas
        for replica in &shard[1..] {
            if let Some(v) = replica.get(key) {
                return Some(v);
            }
        }

        None
    }
}
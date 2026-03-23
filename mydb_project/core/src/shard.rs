pub fn shard_for(key: u64, shards: usize) -> usize {
    (key as usize) % shards
}
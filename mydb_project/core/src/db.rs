use crossbeam_skiplist::SkipMap;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{channel, Sender};
use std::thread;
use std::time::{Duration, Instant};

use arc_swap::ArcSwap;

use crate::sstable::{SSTable, SSTableWriter};
use crate::cache::LRUCache;

/// WAL batch entry
struct WalEntry {
    key: u64,
    value: Vec<u8>,
}

/// Production DB
pub struct DB {
    /// 🔥 lock-free memtable
    mem: ArcSwap<SkipMap<u64, Vec<u8>>>,

    /// SSTables (opened once)
    sstables: Arc<Mutex<Vec<Arc<SSTable>>>>,

    /// block cache
    cache: Arc<Mutex<LRUCache>>,

    /// WAL batching
    wal_tx: Sender<WalEntry>,

    /// flush pipeline
    flush_tx: Sender<Arc<SkipMap<u64, Vec<u8>>>>,
}

impl DB {
    pub fn open(path: &str) -> Self {
        std::fs::create_dir_all(path).unwrap();

        let mem = ArcSwap::from_pointee(SkipMap::new());
        let sstables = Arc::new(Mutex::new(Vec::new()));
        let cache = Arc::new(Mutex::new(LRUCache::new(50_000)));

        // =========================
        // WAL GROUP COMMIT THREAD
        // =========================
        let (wal_tx, wal_rx) = channel::<WalEntry>();
        let wal_path = path.to_string();

        thread::spawn(move || {
            let mut wal = crate::wal::WAL::open(&wal_path);
            let mut buffer = Vec::new();

            loop {
                let start = Instant::now();

                // batch for 1ms
                while start.elapsed() < Duration::from_millis(1) {
                    if let Ok(entry) = wal_rx.try_recv() {
                        buffer.push(entry);
                    }
                }

                if buffer.is_empty() {
                    continue;
                }

                for e in buffer.drain(..) {
                    wal.append(e.key, &e.value);
                }
            }
        });

        // =========================
        // FLUSH THREAD
        // =========================
        let (flush_tx, flush_rx) = channel();
        let path_clone = path.to_string();
        let sst_clone = sstables.clone();

        thread::spawn(move || {
            let mut id = 0;

            while let Ok(mem) = flush_rx.recv() {
                let data: Vec<_> = mem.iter()
                    .map(|e| (*e.key(), e.value().clone()))
                    .collect();

                let file = format!("{}/sst_{}.db", path_clone, id);
                id += 1;

                let mut writer = SSTableWriter::new(&file);
                writer.write(data);
                writer.finish();

                let table = Arc::new(SSTable::open(&file));

                sst_clone.lock().unwrap().push(table);

                println!("Flushed {}", file);
            }
        });

        // =========================
        // COMPACTION (L0 → L1)
        // =========================
        let sst_compact = sstables.clone();
        let path_compact = path.to_string();

        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(10));

                let mut sst = sst_compact.lock().unwrap();

                if sst.len() < 4 {
                    continue;
                }

                println!("Compaction started...");

                let mut map = std::collections::BTreeMap::new();

                for table in sst.drain(..) {
                    for (k, _) in &table.index {
                        if let Some(v) = table.get(*k) {
                            map.insert(*k, v);
                        }
                    }
                }

                let file = format!("{}/L1_compacted.db", path_compact);

                let mut writer = SSTableWriter::new(&file);
                writer.write(map.into_iter().collect());
                writer.finish();

                sst.push(Arc::new(SSTable::open(&file)));

                println!("Compaction done");
            }
        });

        Self {
            mem,
            sstables,
            cache,
            wal_tx,
            flush_tx,
        }
    }

    /// WRITE
    pub fn put(&self, key: u64, value: Vec<u8>) {
        // WAL (async)
        self.wal_tx.send(WalEntry {
            key,
            value: value.clone(),
        }).unwrap();

        // lock-free memtable
        let mem = self.mem.load();
        mem.insert(key, value.clone());

        // cache update
        self.cache.lock().unwrap().put(key, value);

        // backpressure + flush
        if mem.len() > 10_000 {
            let new_mem = Arc::new(SkipMap::new());
            let old = self.mem.swap(new_mem);

            self.flush_tx.send(old).unwrap();
        }
    }

    /// READ
    pub fn get(&self, key: u64) -> Option<Vec<u8>> {
        // cache first
        if let Some(v) = self.cache.lock().unwrap().get(&key) {
            return Some(v);
        }

        // memtable
        let mem = self.mem.load();
        if let Some(v) = mem.get(&key) {
            return Some(v.value().clone());
        }

        // SSTables
        let sst = self.sstables.lock().unwrap();

        for table in sst.iter().rev() {
            if let Some(v) = table.get(key) {
                self.cache.lock().unwrap().put(key, v.clone());
                return Some(v);
            }
        }

        None
    }
}
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::sstable::{SSTable, SSTableWriter};

pub struct Level {
    pub files: Vec<Arc<SSTable>>,
}

pub struct Compactor {
    pub levels: Arc<Mutex<Vec<Level>>>,
    pub path: String,
}

impl Compactor {
    pub fn start(self) {
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(5));

                let mut levels = self.levels.lock().unwrap();

                if levels[0].files.len() < 4 {
                    continue;
                }

                println!("Compaction L0 → L1");

                let mut map = BTreeMap::new();

                for table in levels[0].files.drain(..) {
                    for (k, _) in &table.index {
                        if let Some(v) = table.get(*k) {
                            map.insert(*k, v);
                        }
                    }
                }

                let file = format!("{}/L1_{}.db", self.path, rand::random::<u64>());

                let mut writer = SSTableWriter::new(&file);
                writer.write(map.into_iter().collect());
                writer.finish();

                let new_table = Arc::new(SSTable::open(&file));

                levels[1].files.push(new_table);
            }
        });
    }
}
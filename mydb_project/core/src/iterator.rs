use std::sync::Arc;

use crate::sstable::SSTable;

pub struct DBIterator {
    tables: Vec<Arc<SSTable>>,
    idx: usize,
}

impl DBIterator {
    pub fn new(tables: Vec<Arc<SSTable>>) -> Self {
        Self { tables, idx: 0 }
    }

    pub fn next(&mut self) -> Option<(u64, &[u8])> {
        while self.idx < self.tables.len() {
            let table = &self.tables[self.idx];

            if let Some((k, offset)) = table.index.get(0) {
                let len = u32::from_le_bytes(
                    table.mmap[offset+8..offset+12].try_into().unwrap()
                ) as usize;

                let start = offset + 12;
                let slice = &table.mmap[start..start+len];

                self.idx += 1;
                return Some((*k, slice));
            }

            self.idx += 1;
        }

        None
    }
}
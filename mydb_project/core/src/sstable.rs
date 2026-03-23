use std::fs::File;
use std::io::{Write, BufWriter};
use memmap2::Mmap;
use std::fs::OpenOptions;
const BLOOM_BITS: usize = 8_000_000;

pub struct Bloom {
    bits: Vec<u8>,
}

impl Bloom {
    pub fn new() -> Self {
        Self {
            bits: vec![0; BLOOM_BITS / 8],
        }
    }

    fn set(&mut self, idx: usize) {
        self.bits[idx / 8] |= 1 << (idx % 8);
    }

    fn get(&self, idx: usize) -> bool {
        (self.bits[idx / 8] & (1 << (idx % 8))) != 0
    }

    fn hash1(k: u64) -> usize { (k as usize) % BLOOM_BITS }
    fn hash2(k: u64) -> usize { ((k >> 16) as usize) % BLOOM_BITS }
    fn hash3(k: u64) -> usize { ((k >> 32) as usize) % BLOOM_BITS }

    pub fn insert(&mut self, k: u64) {
        self.set(Self::hash1(k));
        self.set(Self::hash2(k));
        self.set(Self::hash3(k));
    }

    pub fn contains(&self, k: u64) -> bool {
        self.get(Self::hash1(k)) &&
        self.get(Self::hash2(k)) &&
        self.get(Self::hash3(k))
    }
}

pub struct SSTable {
    mmap: Mmap,
    index: Vec<(u64, usize)>,
    bloom: Bloom,
}

pub struct SSTableWriter {
    writer: BufWriter<File>,
}

impl SSTableWriter {
    pub fn new(path: &str) -> Self {
        Self {
            writer: BufWriter::new(File::create(path).unwrap()),
        }
    }

    pub fn write(&mut self, mut data: Vec<(u64, Vec<u8>)>) {
        data.sort_by_key(|(k, _)| *k);

        for (k, v) in data {
            self.writer.write_all(&k.to_le_bytes()).unwrap();
            self.writer.write_all(&(v.len() as u32).to_le_bytes()).unwrap();
            self.writer.write_all(&v).unwrap();
        }
    }

    pub fn finish(mut self) {
        self.writer.flush().unwrap();
        // after flush
let bloom_file = format!("{}.bloom", path);
std::fs::write(bloom_file, &self.bloom.bits).unwrap();
    }
}

impl SSTable {
    pub fn open(path: &str) -> Self {
        let bloom_path = format!("{}.bloom", path);

let bloom = if let Ok(bits) = std::fs::read(&bloom_path) {
    Bloom { bits }
} else {
    // fallback build
    let mut bloom = Bloom::new();
    for (k, _) in &index {
        bloom.insert(*k);
    }
    bloom
};
        let file = File::open(path).unwrap();
        let mmap = unsafe { Mmap::map(&file).unwrap() };

        let mut index = Vec::new();
        let mut bloom = Bloom::new();

        let mut i = 0;
        while i < mmap.len() {
            let key = u64::from_le_bytes(mmap[i..i+8].try_into().unwrap());

            index.push((key, i));
            bloom.insert(key);

            let len = u32::from_le_bytes(mmap[i+8..i+12].try_into().unwrap()) as usize;
            i += 8 + 4 + len;
        }

        Self { mmap, index, bloom }
    }

    pub fn get(&self, key: u64) -> Option<Vec<u8>> {
        if !self.bloom.contains(key) {
            return None;
        }

        match self.index.binary_search_by_key(&key, |(k, _)| *k) {
            Ok(pos) => {
                let offset = self.index[pos].1;
                let len = u32::from_le_bytes(
                    self.mmap[offset+8..offset+12].try_into().unwrap()
                ) as usize;

                let start = offset + 12;
                Some(self.mmap[start..start+len].to_vec())
            }
            _ => None,
        }
    }
}
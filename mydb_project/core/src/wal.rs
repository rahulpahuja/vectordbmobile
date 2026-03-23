use std::fs::{OpenOptions, File};
use std::io::{Write, BufReader, Read, Seek, SeekFrom};

pub struct WAL {
    file: File,
}

impl WAL {
    pub fn open(path: &str) -> Self {
        std::fs::create_dir_all(path).unwrap();

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(format!("{}/wal.log", path))
            .unwrap();

        Self { file }
    }

    pub fn append(&mut self, key: u64, value: &[u8]) {
        self.file.write_all(&key.to_le_bytes()).unwrap();
        self.file.write_all(&(value.len() as u32).to_le_bytes()).unwrap();
        self.file.write_all(value).unwrap();
        self.file.sync_all().unwrap();
    }

    pub fn replay(&mut self) -> Vec<(u64, Vec<u8>)> {
        let mut reader = BufReader::new(&self.file);
        reader.seek(SeekFrom::Start(0)).unwrap();

        let mut res = vec![];

        loop {
            let mut key = [0u8; 8];
            if reader.read_exact(&mut key).is_err() {
                break;
            }

            let mut len = [0u8; 4];
            reader.read_exact(&mut len).unwrap();
            let len = u32::from_le_bytes(len) as usize;

            let mut val = vec![0u8; len];
            reader.read_exact(&mut val).unwrap();

            res.push((u64::from_le_bytes(key), val));
        }

        res
    }
}
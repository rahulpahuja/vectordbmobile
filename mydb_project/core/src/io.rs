use std::fs::File;
use std::io::Write;

pub fn async_write(path: &str, data: &[u8]) {
    std::thread::spawn(move || {
        let mut f = File::create(path).unwrap();
        f.write_all(data).unwrap();
    });
}
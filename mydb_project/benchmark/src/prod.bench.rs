use mydb_core::DB;
use std::time::Instant;

fn main() {
    let db = DB::open("./data");

    let n = 1_000_000;

    let start = Instant::now();

    for i in 0..n {
        db.put(i, b"value".to_vec());
    }

    let write = start.elapsed().as_secs_f64();

    let start = Instant::now();

    for i in 0..n {
        db.get(i);
    }

    let read = start.elapsed().as_secs_f64();

    println!("Writes/sec: {:.2}", n as f64 / write);
    println!("Reads/sec: {:.2}", n as f64 / read);
}
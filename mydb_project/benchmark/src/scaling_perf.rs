use mydb_core::DB;
use std::time::Instant;

fn run_scale(db: &DB, count: u64) {
    println!("\n====================================");
    println!("Scale Test: {} records", count);
    println!("====================================");

    // WRITE TEST
    let start = Instant::now();

    for i in 0..count {
        db.put(i, b"value".to_vec());
    }

    let write_time = start.elapsed().as_secs_f64();
    let write_ops = count as f64 / write_time;

    // READ TEST
    let start = Instant::now();

    for i in 0..count {
        db.get(i);
    }

    let read_time = start.elapsed().as_secs_f64();
    let read_ops = count as f64 / read_time;

    // LATENCY
    let write_latency_us = (write_time * 1_000_000.0) / count as f64;
    let read_latency_us = (read_time * 1_000_000.0) / count as f64;

    println!("WRITE:");
    println!("  Total time: {:.3}s", write_time);
    println!("  Ops/sec: {:.2}", write_ops);
    println!("  Avg latency: {:.2} µs", write_latency_us);

    println!("READ:");
    println!("  Total time: {:.3}s", read_time);
    println!("  Ops/sec: {:.2}", read_ops);
    println!("  Avg latency: {:.2} µs", read_latency_us);
}

fn main() {
    let db = DB::open("./data");

    // Warmup
    println!("Warmup...");
    for i in 0..1000 {
        db.put(i, b"warmup".to_vec());
    }

    // Scaling tests
    let scales = vec![
        1,
        100,
        1_000,
        10_000,
        100_000,
        1_000_000, // 10 lakh
        10_000_000, // 1 crore (optional, heavy)
    ];

    for s in scales {
        run_scale(&db, s);
    }

    println!("\nDONE");
}
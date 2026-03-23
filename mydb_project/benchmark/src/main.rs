use mydb_core::DB;

fn main() {
    let mut db = DB::open("./data");

    for i in 0..5000 {
        db.put(i, b"value".to_vec());
    }

    for i in 0..5000 {
        assert!(db.get(i).is_some());
    }

    println!("REAL LSM WORKING");
}
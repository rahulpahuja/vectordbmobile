use axum::{routing::{get, post}, Router, Json};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use mydb_core::DB;

#[derive(Deserialize)]
struct PutReq { key: u64, value: String }

#[derive(Serialize)]
struct GetResp { value: Option<String> }

#[tokio::main]
async fn main() {
    let db = Arc::new(DB::open("./data"));

    let app = Router::new()
        .route("/put", post({
            let db = db.clone();
            move |Json(req): Json<PutReq>| async move {
                db.put(req.key, req.value.into_bytes());
                "ok"
            }
        }))
        .route("/get/:key", get({
            let db = db.clone();
            move |axum::extract::Path(key): axum::extract::Path<u64>| async move {
                let v = db.get(key).map(|v| String::from_utf8(v).unwrap());
                Json(GetResp { value: v })
            }
        }));

    println!("Server: 0.0.0.0:8080");

    axum::serve(
        tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap(),
        app
    ).await.unwrap();
}
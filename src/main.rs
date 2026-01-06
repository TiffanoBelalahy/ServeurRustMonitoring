use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use axum::{Json, extract::State};
use axum::extract::Path;
use axum::{Router, routing::{get, post}};
use tower_http::cors::CorsLayer;
use tokio::net::TcpListener;


#[derive(Clone, Serialize, Deserialize)]
struct Metrics {
    host_id: String,
    os: String,
    cpu_usage: f32,
    memory_used: u64,
    total_memory: u64,
    process_count: usize,
    timestamp: u64,
}

type Db = Arc<Mutex<HashMap<String, Metrics>>>;


//POST /api/metrics
async fn push_metrics(
    State(db): State<Db>,
    Json(data): Json<Metrics>,
) {
    db.lock().unwrap().insert(data.host_id.clone(), data);
}

//GET /api/hosts
async fn list_hosts(
    State(db): State<Db>,
) -> Json<Vec<String>> {
    let hosts = db
        .lock()
        .unwrap()
        .keys()
        .cloned()
        .collect();

    Json(hosts)
}

//GET /api/metrics/{host_id}
async fn get_metrics(
    Path(host_id): Path<String>,
    State(db): State<Db>,
) -> Json<Option<Metrics>> {
    Json(db.lock().unwrap().get(&host_id).cloned())
}

//Assemblage du serveur
#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(HashMap::new()));

    let app = Router::new()
        .route("/api/metrics", post(push_metrics))
        .route("/api/hosts", get(list_hosts))
        .route("/api/metrics/:host_id", get(get_metrics))
        .with_state(db)
        .layer(CorsLayer::permissive());

    println!("🚀 Server running on http://0.0.0.0:3000");

    let listener = TcpListener::bind("0.0.0.0:3000")
    .await
    .unwrap();

println!("🚀 Server running on http://0.0.0.0:3000");

axum::serve(listener, app)
    .await
    .unwrap();
}
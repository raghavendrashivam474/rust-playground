use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Serialize, Deserialize)]
struct Note {
    id: u64,
    title: String,
    content: String,
    created_at: u64,
}

#[derive(Deserialize)]
struct CreateNote {
    title: String,
    content: String,
}

// Thread-safe shared state across all async worker tasks
type AppState = Arc<RwLock<HashMap<u64, Note>>>;

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/", get(health_check))
        .route("/notes", get(list_notes).post(create_note))
        .route("/notes/{id}", get(get_note).delete(delete_note))
        .with_state(state);

    let addr = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    println!("==================================================");
    println!("  RUST_API — Async Tokio + Axum JSON Server");
    println!("==================================================");
    println!("  Listening on : http://{}", addr);
    println!("  Endpoints:");
    println!("    GET    /notes       -> List all notes");
    println!("    POST   /notes       -> Create JSON note");
    println!("    GET    /notes/:id   -> Fetch note by ID");
    println!("    DELETE /notes/:id   -> Delete note by ID");
    println!("==================================================\n");

    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "RUST_API is online and running asynchronously!"
}

async fn list_notes(State(state): State<AppState>) -> Json<Vec<Note>> {
    let db = state.read().unwrap();
    let mut notes: Vec<Note> = db.values().cloned().collect();
    notes.sort_by_key(|n| n.id);
    Json(notes)
}

async fn create_note(
    State(state): State<AppState>,
    Json(payload): Json<CreateNote>,
) -> (StatusCode, Json<Note>) {
    let mut db = state.write().unwrap();
    let id = (db.len() as u64) + 1;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let note = Note {
        id,
        title: payload.title,
        content: payload.content,
        created_at: now,
    };

    db.insert(id, note.clone());
    (StatusCode::CREATED, Json(note))
}

async fn get_note(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Note>, StatusCode> {
    let db = state.read().unwrap();
    db.get(&id).cloned().map(Json).ok_or(StatusCode::NOT_FOUND)
}

async fn delete_note(State(state): State<AppState>, Path(id): Path<u64>) -> StatusCode {
    let mut db = state.write().unwrap();
    if db.remove(&id).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

//! Rust Masterclass Part 2: Episode 2
//! Topic: Building Production Web APIs with Axum Framework
//! YouTube Channel: Code Plus (@codeplusdev)

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

/// User entity model
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}

/// Request payload for creating a user
#[derive(Deserialize, Debug)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

/// Shared application state across Tokio worker threads
pub type AppState = Arc<Mutex<Vec<User>>>;

/// Health check route handler
async fn health_check() -> &'static str {
    "OK: Server Healthy"
}

/// User creation handler utilizing Axum's type-safe State and Json extractors
async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    let mut users = state.lock().unwrap();
    let new_id = (users.len() + 1) as u64;

    let user = User {
        id: new_id,
        name: payload.name,
        email: payload.email,
    };

    users.push(user.clone());
    println!("✅ [Axum API] Created User #{}: {} ({})", user.id, user.name, user.email);

    (StatusCode::CREATED, Json(user))
}

#[tokio::main]
async fn main() {
    println!("==========================================================");
    println!("🦀 Code Plus | Rust Masterclass Part 2: Episode 2");
    println!("🚀 Framework: Axum Web API (Tokio Runtime)");
    println!("==========================================================
");

    // Initialize thread-safe shared state
    let state: AppState = Arc::new(Mutex::new(Vec::new()));

    // Construct application router with type-safe handlers
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/users", post(create_user))
        .with_state(state);

    // Bind TCP socket
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP listener");

    println!("⚡ Axum Production Server listening on http://127.0.0.1:3000");
    println!("   - GET  /health");
    println!("   - POST /api/users");
    println!("----------------------------------------------------------");

    // Serve application with graceful Tokio execution
    axum::serve(listener, app)
        .await
        .expect("Server error occurred");
}

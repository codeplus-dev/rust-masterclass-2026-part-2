//! Rust Masterclass Part 2: Episode 3
//! Topic: Production Database Integration with SQLx & PostgreSQL
//! YouTube Channel: Code Plus (@codeplusdev)

use axum::{
    extract::State,
    http::StatusCode,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, PgPool};

/// User database record & API response model
#[derive(Serialize, Deserialize, FromRow, Debug, Clone)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
}

/// Request payload for creating a user
#[derive(Deserialize, Debug)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

/// Initialize a multiplexed PostgreSQL connection pool
async fn init_db_pool() -> PgPool {
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:secret@localhost:5432/axum_prod".to_string());

    PgPoolOptions::new()
        .max_connections(20)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL")
}

/// Create a new user using compile-time verified SQLx query_as! macro
async fn create_user(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    let user = sqlx::query_as!(
        User,
        "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email",
        payload.name,
        payload.email
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    println!("✅ [PostgreSQL] Created User #{}: {} ({})", user.id, user.name, user.email);
    Ok((StatusCode::CREATED, Json(user)))
}

/// Fetch all users ordered by ID
async fn get_users(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<User>>, StatusCode> {
    let users = sqlx::query_as!(
        User,
        "SELECT id, name, email FROM users ORDER BY id"
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(users))
}

#[tokio::main]
async fn main() {
    println!("==========================================================");
    println!("🦀 Code Plus | Rust Masterclass Part 2: Episode 3");
    println!("🐘 Database: PostgreSQL + SQLx (Compile-Time Verified)");
    println!("==========================================================\n");

    let pool = init_db_pool().await;

    // Run embedded database migrations automatically on startup
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run SQLx migrations");

    println!("✅ [SQLx] Database migrations applied cleanly.");

    let app = Router::new()
        .route("/api/users", post(create_user).get(get_users))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP listener");

    println!("🚀 Axum + PostgreSQL API listening on http://127.0.0.1:3000");
    println!("   - POST /api/users");
    println!("   - GET  /api/users");
    println!("----------------------------------------------------------");

    axum::serve(listener, app)
        .await
        .expect("Server error occurred");
}

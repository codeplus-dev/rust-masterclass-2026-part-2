//! Rust Masterclass Part 2: Episode 4
//! Topic: JWT Authentication & Custom Axum Middleware
//! YouTube Channel: Code Plus (@codeplusdev)

mod auth;
mod middleware;

use axum::{
    extract::Extension,
    http::StatusCode,
    middleware as axum_mw,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use auth::{hash_password, sign_jwt, verify_password};
use middleware::{require_auth, CurrentUser};

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    access_token: String,
    token_type: String,
}

async fn login(
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // Demo user verification using Argon2id hashed password
    let stored_hash = hash_password("rust_prod_2026")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if payload.email != "elena@rust.dev" || !verify_password(&payload.password, &stored_hash) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let token = sign_jwt("usr_94812", "admin")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
    }))
}

async fn get_profile(
    Extension(user): Extension<CurrentUser>,
) -> Json<CurrentUser> {
    Json(user)
}

#[tokio::main]
async fn main() {
    println!("==========================================================");
    println!("Code Plus | Rust Masterclass Part 2: Episode 4");
    println!("Security: JWT + Argon2id + Custom Axum Middleware");
    println!("==========================================================\n");

    let protected_routes = Router::new()
        .route("/api/profile", get(get_profile))
        .route_layer(axum_mw::from_fn(require_auth));

    let app = Router::new()
        .route("/login", post(login))
        .merge(protected_routes);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP listener");

    println!("Auth API listening on http://127.0.0.1:3000");
    println!("  - POST /login       (Public)");
    println!("  - GET  /api/profile (Protected by JWT Middleware)");
    println!("----------------------------------------------------------");

    axum::serve(listener, app)
        .await
        .expect("Server error occurred");
}

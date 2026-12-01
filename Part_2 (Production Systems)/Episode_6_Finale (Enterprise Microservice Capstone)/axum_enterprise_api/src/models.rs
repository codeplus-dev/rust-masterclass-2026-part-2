use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: String,
    pub user_id: Uuid,
}

#[derive(FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub password_hash: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct CreateOrderRequest {
    pub item: String,
    pub amount_cents: i64,
}

#[derive(Serialize, FromRow)]
pub struct OrderResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub item: String,
    pub amount_cents: i64,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

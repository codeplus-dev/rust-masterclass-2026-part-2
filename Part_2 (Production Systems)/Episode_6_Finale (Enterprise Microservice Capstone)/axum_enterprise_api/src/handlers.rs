use axum::{extract::{Path, State}, http::StatusCode, Extension, Json};
use sqlx::PgPool;
use uuid::Uuid;
use crate::auth::{hash_password, sign_jwt, verify_password};
use crate::error::AppError;
use crate::middleware::CurrentUser;
use crate::models::{AuthResponse, CreateOrderRequest, LoginRequest, OrderResponse, RegisterRequest, UserRow};

pub async fn health_check() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::OK, Json(serde_json::json!({ "status": "healthy" })))
}

pub async fn register(
    State(pool): State<PgPool>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let email = payload.email.trim().to_lowercase();
    if !email.contains('@') || payload.password.len() < 8 {
        return Err(AppError::BadRequest("Valid email and password (min 8 chars) required".into()));
    }
    let password_hash = hash_password(&payload.password).map_err(|e| AppError::Internal(e.to_string()))?;
    let user_id = Uuid::new_v4();

    let res = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO users (id, email, password_hash, role) VALUES ($1, $2, $3, 'member') RETURNING id"
    )
    .bind(user_id)
    .bind(&email)
    .bind(&password_hash)
    .fetch_one(&pool)
    .await;

    let inserted_id = match res {
        Ok(id) => id,
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            return Err(AppError::Conflict("Email is already registered".into()));
        }
        Err(err) => return Err(AppError::Database(err)),
    };

    tracing::info!(user_id = %inserted_id, "New user registered");
    let access_token = sign_jwt(&inserted_id.to_string(), "member")
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(AuthResponse {
        access_token,
        token_type: "Bearer".into(),
        user_id: inserted_id,
    })))
}

pub async fn login(
    State(pool): State<PgPool>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let email = payload.email.trim().to_lowercase();
    let user = sqlx::query_as::<_, UserRow>(
        "SELECT id, password_hash, role FROM users WHERE email = $1"
    )
    .bind(&email)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::Unauthorized)?;

    if !verify_password(&payload.password, &user.password_hash) {
        return Err(AppError::Unauthorized);
    }

    let access_token = sign_jwt(&user.id.to_string(), &user.role)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(AuthResponse {
        access_token,
        token_type: "Bearer".into(),
        user_id: user.id,
    }))
}

pub async fn create_order(
    State(pool): State<PgPool>,
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<OrderResponse>), AppError> {
    if payload.item.trim().is_empty() || payload.amount_cents <= 0 {
        return Err(AppError::BadRequest("Item and positive amount_cents required".into()));
    }
    let owner_id = Uuid::parse_str(&user.user_id).map_err(|_| AppError::Unauthorized)?;
    let order_id = Uuid::new_v4();

    let order = sqlx::query_as::<_, OrderResponse>(
        "INSERT INTO orders (id, user_id, item, amount_cents, status) VALUES ($1, $2, $3, $4, 'confirmed') RETURNING id, user_id, item, amount_cents, status, created_at"
    )
    .bind(order_id)
    .bind(owner_id)
    .bind(payload.item.trim())
    .bind(payload.amount_cents)
    .fetch_one(&pool)
    .await?;

    tracing::info!(order_id = %order.id, user_id = %owner_id, "Order created cleanly");
    Ok((StatusCode::CREATED, Json(order)))
}

pub async fn list_orders(
    State(pool): State<PgPool>,
    Extension(user): Extension<CurrentUser>,
) -> Result<Json<Vec<OrderResponse>>, AppError> {
    let owner_id = Uuid::parse_str(&user.user_id).map_err(|_| AppError::Unauthorized)?;
    let orders = sqlx::query_as::<_, OrderResponse>(
        "SELECT id, user_id, item, amount_cents, status, created_at FROM orders WHERE user_id = $1 ORDER BY created_at DESC"
    )
    .bind(owner_id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(orders))
}

pub async fn get_order(
    State(pool): State<PgPool>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderResponse>, AppError> {
    let owner_id = Uuid::parse_str(&user.user_id).map_err(|_| AppError::Unauthorized)?;
    let order = sqlx::query_as::<_, OrderResponse>(
        "SELECT id, user_id, item, amount_cents, status, created_at FROM orders WHERE id = $1 AND user_id = $2"
    )
    .bind(id)
    .bind(owner_id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(order))
}

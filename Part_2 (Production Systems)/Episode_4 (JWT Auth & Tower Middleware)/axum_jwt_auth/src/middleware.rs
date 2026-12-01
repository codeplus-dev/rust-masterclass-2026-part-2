//! Custom Axum Auth Middleware (Tower FromFn Layer)

use axum::{
    extract::Request,
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::Response,
};
use serde::Serialize;

use crate::auth::verify_jwt;

#[derive(Clone, Debug, Serialize)]
pub struct CurrentUser {
    pub user_id: String,
    pub role: String,
}

pub async fn require_auth(
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|val| val.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims = verify_jwt(token).map_err(|_| StatusCode::UNAUTHORIZED)?;

    req.extensions_mut().insert(CurrentUser {
        user_id: claims.sub,
        role: claims.role,
    });

    Ok(next.run(req).await)
}

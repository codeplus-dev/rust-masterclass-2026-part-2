use axum::{
    extract::Request,
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};
use serde::Serialize;
use crate::auth::verify_jwt;
use crate::error::AppError;

#[derive(Clone, Debug, Serialize)]
pub struct CurrentUser {
    pub user_id: String,
    pub role: String,
}

pub async fn require_auth(mut req: Request, next: Next) -> Result<Response, AppError> {
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|val| val.to_str().ok())
        .ok_or(AppError::Unauthorized)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(AppError::Unauthorized)?;

    let claims = verify_jwt(token).map_err(|_| AppError::Unauthorized)?;

    req.extensions_mut().insert(CurrentUser {
        user_id: claims.sub,
        role: claims.role,
    });

    Ok(next.run(req).await)
}

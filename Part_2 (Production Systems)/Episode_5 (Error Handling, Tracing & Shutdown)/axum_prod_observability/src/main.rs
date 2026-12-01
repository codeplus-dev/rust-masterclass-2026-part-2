//! Rust Masterclass Part 2: Episode 5
//! Topic: Production Error Handling, Tracing & Graceful Shutdown
//! YouTube Channel: Code Plus (@codeplusdev)

mod error;
mod telemetry;

use axum::{extract::Path, routing::get, Json, Router};
use serde::Serialize;
use tokio::signal;
use tower_http::trace::TraceLayer;

use error::AppError;
use telemetry::init_tracing;

#[derive(Serialize)]
struct Order {
    id: u64,
    item: String,
    amount_usd: f64,
    status: String,
}

async fn get_order(Path(id): Path<u64>) -> Result<Json<Order>, AppError> {
    if id == 0 {
        return Err(AppError::ValidationFailed(
            "Order ID must be greater than zero".to_string(),
        ));
    }

    if id != 101 {
        return Err(AppError::NotFound);
    }

    tracing::info!(order_id = id, "Fetched order cleanly");
    Ok(Json(Order {
        id,
        item: "Enterprise Rust Cluster License".to_string(),
        amount_usd: 499.00,
        status: "confirmed".to_string(),
    }))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::warn!("Shutdown signal received, draining active requests...");
}

#[tokio::main]
async fn main() {
    init_tracing();

    let app = Router::new()
        .route("/api/orders/:id", get(get_order))
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP listener");

    tracing::info!(addr = "127.0.0.1:3000", "Production API listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server error occurred");

    tracing::info!("Server drained and shut down cleanly.");
}

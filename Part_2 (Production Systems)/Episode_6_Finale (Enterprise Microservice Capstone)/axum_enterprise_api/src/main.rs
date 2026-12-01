mod auth;
mod error;
mod handlers;
mod middleware;
mod models;
mod telemetry;

use axum::{extract::FromRef, middleware as axum_mw, routing::{get, post}, Router};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tokio::signal;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
struct AppState {
    db: PgPool,
}

impl FromRef<AppState> for PgPool {
    fn from_ref(state: &AppState) -> Self {
        state.db.clone()
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("Failed to install Ctrl+C handler");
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
    dotenvy::dotenv().ok();
    telemetry::init_tracing();

    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://rustuser:rustpass@127.0.0.1:5432/enterprise_db".into());

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL pool");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to execute database migrations");

    let protected = Router::new()
        .route("/api/orders", get(handlers::list_orders).post(handlers::create_order))
        .route("/api/orders/:id", get(handlers::get_order))
        .route_layer(axum_mw::from_fn(middleware::require_auth));

    let app = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/auth/register", post(handlers::register))
        .route("/auth/login", post(handlers::login))
        .merge(protected)
        .with_state(AppState { db: pool })
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind TCP listener on port 3000");

    tracing::info!(addr = "0.0.0.0:3000", "Production Microservice listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Axum server exited with error");

    tracing::info!("Server drained and shut down cleanly.");
}

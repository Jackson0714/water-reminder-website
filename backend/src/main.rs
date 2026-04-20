mod auth;
mod water;
mod user;
mod error;
mod jwt;

use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use std::sync::Arc;

pub use crate::error::{AppError, AppResult};

pub type AppState = Arc<GlobalState>;

pub struct GlobalState {
    pub db: sqlx::PgPool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://water:water123@127.0.0.1:5432/water_tracker".to_string());

    let pool = sqlx::PgPool::connect(&database_url).await?;
    tracing::info!("Database connected");

    let state = Arc::new(GlobalState { db: pool });

    let app = Router::new()
        .nest("/api/auth", auth::routes())
        .nest("/api/water", water::routes())
        .nest("/api/admin", user::routes())
        .layer(CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    tracing::info!("Server running on http://0.0.0.0:8080");
    axum::serve(listener, app).await?;

    Ok(())
}

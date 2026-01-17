mod config;
mod errors;
mod handlers;
mod models;
mod repository;
mod utils;

use crate::{
    config::{Config},
    handlers::{create_user, delete_user, get_user, list_users, update_user},
    models::AppState,
    repository::UserRepository,
};

use anyhow::Result;
use axum::{
    routing::{get, post},
    Router,
};
use dashmap::DashMap;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber;

#[tokio::main(flavor = "multi_thread", worker_threads = 8)]
async fn main() -> Result<()> {
    // Initializes the tracing logger (with console output).
    tracing_subscriber::fmt::init();

    // Load configuration from environment variables
    let config = Config::from_env().map_err(|e| anyhow::anyhow!(e))?;

    // Create the database in memory (concurrent)
    let dashmap_db = Arc::new(DashMap::new());
    let repo = UserRepository::new(dashmap_db);

    // Application status
    let app_state = AppState { repo };

    // Define routes
    let app = Router::new()
        .route("/users", post(create_user).get(list_users))
        .route("/users/{id}", get(get_user).put(update_user).delete(delete_user))
        .with_state(app_state)
        .layer(TraceLayer::new_for_http());

    // Build address from configuration
    let addr = format!("{}:{}", config.host, config.port)
        .parse::<std::net::SocketAddr>()
        .expect("Invalid socket address");

    tracing::info!("Server running on http://{}", addr);

    // Start server with a TcpListener in async mode
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Listening on {}", listener.local_addr()?);

    // Serve with Axum/Hyper
    axum::serve(listener, app.into_make_service())
        .await
        .map_err(|e| anyhow::anyhow!(e))?;

    Ok(())
}

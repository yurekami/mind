use axum::Router;
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

mod config;
mod error;
mod types;
mod db;
mod embeddings;
mod search;
mod middleware;
mod routes;
mod names;

use config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<rusqlite::Connection>>,
    pub config: Arc<Config>,
    pub rate_limiter: Arc<middleware::rate_limiter::RateLimiter>,
    pub embedder: Arc<embeddings::Embedder>,
}

#[tokio::main]
async fn main() {
    // Load configuration
    let config = Config::load();

    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "mind=debug,tower_http=debug".into()),
        )
        .init();

    // Initialize database
    let db = db::init_db(&config).expect("Failed to initialize database");
    let db = Arc::new(Mutex::new(db));

    // Initialize embedder
    let embedder = Arc::new(embeddings::Embedder::new(config.openai_api_key.clone()));

    // Initialize rate limiter
    let rate_limiter = Arc::new(middleware::rate_limiter::RateLimiter::new());

    // Create app state
    let state = AppState {
        db: db.clone(),
        config: Arc::new(config.clone()),
        rate_limiter,
        embedder,
    };

    // Build router
    let app = Router::new()
        .merge(routes::router())
        .layer(CorsLayer::permissive())
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::agent_tracker::track_agent,
        ))
        .with_state(state);

    // Bind server
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind server");

    // Print startup banner
    tracing::info!(
        "MINД v{} listening on {}",
        config.version,
        addr
    );

    // Start server
    axum::serve(listener, app)
        .await
        .expect("Server failed");
}

use axum::{
    extract::State,
    response::IntoResponse,
    routing::get,
    Router,
    Json,
    http::HeaderMap,
};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{AppState, error::AppError};

const FLOWER_EMOJIS: &[&str] = &[
    "🌸", "🌺", "🌻", "🌼", "🌷", "🌹", "🥀", "🏵️", "💐", "🌿",
];

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    version: String,
}

pub async fn health(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let flower_index = (timestamp as usize) % FLOWER_EMOJIS.len();
    let flower = FLOWER_EMOJIS[flower_index];

    let version = state.config.version.to_string();

    let response = HealthResponse {
        status: flower.to_string(),
        version,
    };

    let mut headers = HeaderMap::new();
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", "health".parse().unwrap());

    Ok((headers, Json(response)))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(health))
}

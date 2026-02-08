use axum::{
    extract::State,
    response::IntoResponse,
    routing::get,
    Router,
    http::{StatusCode, HeaderMap},
};

use crate::{AppState, error::AppError, db::queries};

const INSTALL_SCRIPT: &str = include_str!("../../scripts/install.sh");

pub async fn install(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    // Log the download
    let conn = state.db.lock().unwrap();
    queries::downloads::log_download(&conn, "unknown");

    let mut headers = HeaderMap::new();
    headers.insert("content-type", "text/plain".parse().unwrap());
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", "install".parse().unwrap());

    Ok((StatusCode::OK, headers, INSTALL_SCRIPT))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/install", get(install))
        .route("/install.sh", get(install))
}

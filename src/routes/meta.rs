use axum::{
    extract::State,
    response::IntoResponse,
    routing::get,
    Router,
    Json,
    http::HeaderMap,
};
use serde::Serialize;

use crate::{AppState, error::AppError, db::queries};

#[derive(Serialize)]
struct MetaResponse {
    version: String,
    thoughts: i64,
    agents: i64,
    downloads: i64,
}

pub async fn meta(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let conn = state.db.lock().unwrap();

    let thoughts = queries::thoughts::get_thoughts_count(&conn);
    let agents = queries::agents::get_agents_count(&conn);
    let downloads = queries::downloads::get_downloads_count(&conn);

    let response = MetaResponse {
        version: state.config.version.to_string(),
        thoughts,
        agents,
        downloads,
    };

    let mut headers = HeaderMap::new();
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", "meta".parse().unwrap());

    Ok((headers, Json(response)))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/meta", get(meta))
}

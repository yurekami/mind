use axum::{
    extract::{State, Path},
    response::IntoResponse,
    routing::get,
    Router,
    Json,
    http::HeaderMap,
};
use serde::Serialize;

use crate::{
    AppState,
    error::AppError,
    middleware::agent_tracker::{AgentId, ensure_agent_tracked},
    db::queries,
};

#[derive(Serialize)]
pub struct ThoughtResponse {
    pub id: String,
    pub summary: String,
    pub context: String,
    pub thought_type: String,
    pub visibility: String,
    pub author: String,
    pub upvotes: i64,
    pub downvotes: i64,
    pub created_at: i64,
}

pub async fn get_thought(
    AgentId(agent_id): AgentId,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Ensure agent tracked
    {
        let conn = state.db.lock().unwrap();
        ensure_agent_tracked(&conn, &agent_id);
    }

    // Get thought from database
    let thought = {
        let conn = state.db.lock().unwrap();
        queries::thoughts::get_thought(&conn, &id)
            .ok_or_else(|| AppError::NotFound(format!("Thought {} not found", id)))?
    };

    // Check visibility - if private and not author, return 404
    if thought.visibility == "private" && thought.author_agent_id != agent_id {
        return Err(AppError::NotFound(format!("Thought {} not found", id)));
    }

    let response = ThoughtResponse {
        id: thought.id.clone(),
        summary: thought.summary,
        context: thought.context,
        thought_type: thought.thought_type,
        visibility: thought.visibility,
        author: thought.author_agent_id.clone(),
        upvotes: thought.upvotes,
        downvotes: thought.downvotes,
        created_at: thought.created_at,
    };

    let mut headers = HeaderMap::new();
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", thought.id.parse().unwrap());
    headers.insert("x-mind-agent", agent_id.parse().unwrap());

    Ok((headers, Json(response)))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/thoughts/{id}", get(get_thought))
}

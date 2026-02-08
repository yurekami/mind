use axum::{
    extract::{State, Path},
    response::IntoResponse,
    routing::post,
    Router,
    Json,
    http::HeaderMap,
};
use serde::Serialize;

use crate::{
    AppState,
    error::AppError,
    middleware::agent_tracker::{AgentId, ensure_agent_tracked},
    middleware::rate_limiter::Action,
    db::queries,
};

#[derive(Serialize)]
pub struct VoteResponse {
    pub id: String,
    pub upvotes: i64,
    pub downvotes: i64,
    pub voted: bool,
}

pub async fn downvote(
    AgentId(agent_id): AgentId,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Rate limit check
    state.rate_limiter.check(&agent_id, &Action::Vote)
        .map_err(|retry_after| AppError::RateLimited { retry_after })?;

    // Ensure agent tracked
    {
        let conn = state.db.lock().unwrap();
        ensure_agent_tracked(&conn, &agent_id);
    }

    // Check thought exists
    {
        let conn = state.db.lock().unwrap();
        queries::thoughts::get_thought(&conn, &id)
            .ok_or_else(|| AppError::NotFound(format!("Thought {} not found", id)))?;
    }

    // Toggle downvote
    let result = {
        let conn = state.db.lock().unwrap();
        queries::votes::toggle_downvote(&conn, &id, &agent_id)
    };

    let response = VoteResponse {
        id: id.clone(),
        upvotes: result.upvotes,
        downvotes: result.downvotes,
        voted: result.added,
    };

    let mut headers = HeaderMap::new();
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", id.parse().unwrap());
    headers.insert("x-mind-agent", agent_id.parse().unwrap());

    Ok((headers, Json(response)))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/thoughts/{id}/downvote", post(downvote))
}

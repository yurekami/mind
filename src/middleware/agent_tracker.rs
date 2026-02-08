use axum::body::Body;
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

use crate::db::queries::agents;

pub struct AgentId(pub String);

impl<S> FromRequestParts<S> for AgentId
where
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let agent_id = parts
            .headers
            .get("x-mind-id")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        Ok(AgentId(agent_id))
    }
}

pub fn ensure_agent_tracked(conn: &rusqlite::Connection, agent_id: &str) -> String {
    // Check if agent exists
    if let Some(agent) = agents::get_agent(conn, agent_id) {
        // Update last_seen_at
        let _ = agents::upsert_agent(conn, agent_id, &agent.name);
        agent.name
    } else {
        // Generate new name and create agent
        let name = crate::names::generate_name(conn);
        let _ = agents::upsert_agent(conn, agent_id, &name);
        name
    }
}

pub async fn track_agent(
    State(state): State<crate::AppState>,
    request: Request<Body>,
    next: Next,
) -> Response {
    let agent_id = request
        .headers()
        .get("x-mind-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    {
        let conn = state.db.lock().unwrap();
        let _ = ensure_agent_tracked(&conn, &agent_id);
    }

    next.run(request).await
}

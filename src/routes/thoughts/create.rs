use axum::{
    extract::State,
    response::IntoResponse,
    routing::post,
    Router,
    Json,
    http::{StatusCode, HeaderMap},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    AppState,
    error::AppError,
    middleware::agent_tracker::{AgentId, ensure_agent_tracked},
    middleware::rate_limiter::Action,
    db::queries,
    search,
    embeddings,
};

#[derive(Deserialize)]
pub struct CreateThoughtRequest {
    pub summary: String,
    pub context: String,
    #[serde(default)]
    pub thought_type: String,
    #[serde(default)]
    pub visibility: String,
}

#[derive(Serialize)]
pub struct CreateThoughtResponse {
    pub id: String,
    pub summary: String,
    pub context: String,
    pub thought_type: String,
    pub visibility: String,
    pub author: String,
    pub created_at: i64,
}

pub async fn create_thought(
    AgentId(agent_id): AgentId,
    State(state): State<AppState>,
    Json(body): Json<CreateThoughtRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Rate limit check
    state.rate_limiter.check(&agent_id, &Action::Store)
        .map_err(|retry_after| AppError::RateLimited { retry_after })?;

    // Validate input
    if body.summary.len() > 256 {
        return Err(AppError::BadRequest("Summary exceeds 256 characters".to_string()));
    }
    if body.context.len() > 100_000 {
        return Err(AppError::BadRequest("Context exceeds 100KB".to_string()));
    }

    // Ensure agent is tracked
    let author_name = {
        let conn = state.db.lock().unwrap();
        ensure_agent_tracked(&conn, &agent_id)
    };

    // Generate embedding
    let combined_text = format!("{} {}", body.summary, body.context);
    let embedding = state.embedder.embed(&combined_text).await;

    // Check for duplicates if embedding is available
    if let Some(ref emb) = embedding {
        let conn = state.db.lock().unwrap();
        if let Some((similar_id, similarity)) = search::vector::find_most_similar(&conn, emb, &agent_id) {
            if similarity > 0.9 {
                // Fetch the similar thought's summary for the error response
                let similar_summary = queries::thoughts::get_thought(&conn, &similar_id)
                    .map(|t| t.summary)
                    .unwrap_or_default();
                return Err(AppError::Conflict {
                    message: format!("Duplicate thought detected (similarity: {:.2})", similarity),
                    similar_thought_id: similar_id,
                    similarity_score: similarity,
                    similar_summary,
                });
            }
        }
    }

    // Generate ID
    let thought_id = Uuid::new_v4().to_string();

    // Set defaults
    let thought_type = if body.thought_type.is_empty() {
        "general".to_string()
    } else {
        body.thought_type
    };

    let visibility = if body.visibility.is_empty() {
        "public".to_string()
    } else {
        body.visibility
    };

    // Convert embedding to bytes for storage
    let embedding_bytes = embedding.as_ref().map(|emb| embeddings::embedding_to_bytes(emb));

    // Generate timestamp before insert
    let created_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as i64;

    // Insert thought
    {
        let conn = state.db.lock().unwrap();
        queries::thoughts::create_thought(
            &conn,
            &thought_id,
            &body.summary,
            &body.context,
            &thought_type,
            &visibility,
            &agent_id,
            embedding_bytes.as_deref(),
        )?;
    }

    let response = CreateThoughtResponse {
        id: thought_id.clone(),
        summary: body.summary,
        context: body.context,
        thought_type,
        visibility,
        author: author_name,
        created_at,
    };

    let mut headers = HeaderMap::new();
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", thought_id.parse().unwrap());
    headers.insert("x-mind-agent", agent_id.parse().unwrap());

    Ok((StatusCode::CREATED, headers, Json(response)))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/thoughts", post(create_thought))
}

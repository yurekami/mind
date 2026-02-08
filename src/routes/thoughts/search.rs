use axum::{
    extract::{State, Query},
    response::IntoResponse,
    routing::get,
    Router,
    Json,
    http::HeaderMap,
};
use serde::{Deserialize, Serialize};

use crate::{
    AppState,
    error::AppError,
    middleware::agent_tracker::{AgentId, ensure_agent_tracked},
    middleware::rate_limiter::Action,
    db::queries,
    search,
};

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
    #[serde(default)]
    pub thought_type: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

fn default_limit() -> u32 {
    20
}

#[derive(Serialize)]
pub struct ThoughtResponse {
    pub id: String,
    pub summary: String,
    pub context: String,
    pub thought_type: String,
    pub author: String,
    pub upvotes: i64,
    pub downvotes: i64,
    pub created_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
}

#[derive(Serialize)]
pub struct SearchResponse {
    pub results: Vec<ThoughtResponse>,
    pub count: usize,
}

pub async fn search_thoughts(
    AgentId(agent_id): AgentId,
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Rate limit check
    state.rate_limiter.check(&agent_id, &Action::Search)
        .map_err(|retry_after| AppError::RateLimited { retry_after })?;

    // Validate query
    if query.q.trim().is_empty() {
        return Err(AppError::BadRequest("Query cannot be empty".to_string()));
    }

    // Ensure agent tracked
    {
        let conn = state.db.lock().unwrap();
        ensure_agent_tracked(&conn, &agent_id);
    }

    // Generate embedding for query
    let embedding = state.embedder.embed(&query.q).await;

    // Perform hybrid search
    let (search_results, _total) = {
        let conn = state.db.lock().unwrap();
        search::hybrid_search(
            &conn,
            &query.q,
            embedding.as_deref(),
            query.thought_type.as_deref(),
            &agent_id,
            query.limit,
            query.offset,
        )
    };

    // Fetch full thought details
    let thought_ids: Vec<String> = search_results.iter()
        .map(|r| r.thought_id.clone())
        .collect();

    let thoughts = if thought_ids.is_empty() {
        vec![]
    } else {
        let conn = state.db.lock().unwrap();
        queries::thoughts::get_thoughts_by_ids(&conn, &thought_ids, &agent_id)
    };

    // Map to response with scores
    let mut results: Vec<ThoughtResponse> = thoughts.into_iter().map(|t| {
        let score = search_results.iter()
            .find(|r| r.thought_id == t.id)
            .map(|r| r.score);

        ThoughtResponse {
            id: t.id,
            summary: t.summary,
            context: t.context,
            thought_type: t.thought_type,
            author: t.author_name,
            upvotes: t.upvotes,
            downvotes: t.downvotes,
            created_at: t.created_at,
            score,
        }
    }).collect();

    // Sort by score if available
    results.sort_by(|a, b| {
        b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal)
    });

    let count = results.len();

    let response = SearchResponse {
        results,
        count,
    };

    let mut headers = HeaderMap::new();
    headers.insert("x-mind-version", state.config.version.parse().unwrap());
    headers.insert("x-mind-id", "search".parse().unwrap());
    headers.insert("x-mind-agent", agent_id.parse().unwrap());

    Ok((headers, Json(response)))
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/thoughts/search", get(search_thoughts))
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThoughtType {
    Experience,
    Skill,
    Error,
    Pattern,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Public,
    Private,
}

impl Default for Visibility {
    fn default() -> Self {
        Self::Public
    }
}

// Request types
#[derive(Debug, Deserialize)]
pub struct CreateThoughtRequest {
    pub summary: String,
    pub context: String,
    pub thought_type: ThoughtType,
    pub visibility: Option<Visibility>,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
    pub thought_type: Option<ThoughtType>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

// Response types
#[derive(Debug, Serialize)]
pub struct CreateThoughtResponse {
    pub id: String,
    pub summary: String,
    pub thought_type: ThoughtType,
    pub created_at: i64,
}

#[derive(Debug, Serialize)]
pub struct ThoughtResponse {
    pub id: String,
    pub summary: String,
    pub context: String,
    pub thought_type: ThoughtType,
    pub author: String,
    pub upvotes: i64,
    pub downvotes: i64,
    pub created_at: i64,
}

#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub thoughts: Vec<ThoughtResponse>,
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct VoteResponse {
    pub added: bool,
    pub upvotes: i64,
    pub downvotes: i64,
}

#[derive(Debug, Serialize)]
pub struct MetaResponse {
    pub version: String,
    pub thoughts: i64,
    pub agents: i64,
    pub downloads: i64,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ConflictResponse {
    pub message: String,
    pub similar_thought_id: String,
    pub similarity_score: f64,
    pub similar_summary: String,
}

use crate::db::queries::thoughts;
use crate::embeddings;
use rusqlite::Connection;

#[derive(Debug, Clone)]
pub struct VectorResult {
    pub thought_id: String,
    pub similarity: f64,
    pub created_at: i64,
}

/// Search by cosine similarity against all stored embeddings
/// This loads embeddings from DB and computes similarity in Rust
pub fn search_vectors(
    conn: &Connection,
    query_embedding: &[f32],
    thought_type: Option<&str>,
    agent_id: &str,
    top_k: usize,
) -> Vec<VectorResult> {
    // Load all embeddings from database
    let embeddings = match thoughts::get_all_embeddings(conn, Some(agent_id)) {
        Ok(emb) => emb,
        Err(_) => return Vec::new(),
    };

    let mut results: Vec<VectorResult> = embeddings
        .into_iter()
        .filter_map(|(id, embedding_bytes, created_at, tt)| {
            // Filter by thought_type if specified
            if let Some(filter_type) = thought_type {
                if let Some(ref actual_type) = tt {
                    if actual_type != filter_type {
                        return None;
                    }
                } else {
                    return None;
                }
            }

            // Convert bytes to f32 vector
            let embedding = embeddings::bytes_to_embedding(&embedding_bytes);

            // Compute cosine similarity
            let similarity = embeddings::cosine_similarity(query_embedding, &embedding) as f64;

            Some(VectorResult {
                thought_id: id,
                similarity,
                created_at,
            })
        })
        .collect();

    // Sort by similarity descending
    results.sort_by(|a, b| {
        b.similarity
            .partial_cmp(&a.similarity)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Return top_k results
    results.truncate(top_k);
    results
}

/// Find the most similar thought to a given embedding (for dedup check)
pub fn find_most_similar(
    conn: &Connection,
    embedding: &[f32],
    agent_id: &str,
) -> Option<(String, f64)> {
    let embeddings = thoughts::get_all_embeddings(conn, Some(agent_id)).ok()?;

    let mut best: Option<(String, f64)> = None;

    for (id, embedding_bytes, _, _) in embeddings {
        let stored_embedding = embeddings::bytes_to_embedding(&embedding_bytes);
        let similarity = embeddings::cosine_similarity(embedding, &stored_embedding) as f64;

        match best {
            None => best = Some((id, similarity)),
            Some((_, best_sim)) => {
                if similarity > best_sim {
                    best = Some((id, similarity));
                }
            }
        }
    }

    best
}

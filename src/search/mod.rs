pub mod fts;
pub mod vector;

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub thought_id: String,
    pub score: f64,
}

/// Run hybrid search: FTS5 + vector similarity
/// Returns thought IDs sorted by final_score descending
pub fn hybrid_search(
    conn: &rusqlite::Connection,
    query: &str,
    query_embedding: Option<&[f32]>,
    thought_type: Option<&str>,
    agent_id: &str,
    limit: u32,
    offset: u32,
) -> (Vec<SearchResult>, i64) {
    // Run FTS5 search
    let fts_results = fts::search_fts5(conn, query, thought_type, agent_id);

    // Run vector search if embedding available
    let vector_results = if let Some(embedding) = query_embedding {
        vector::search_vectors(conn, embedding, thought_type, agent_id, 200)
    } else {
        Vec::new()
    };

    // Build result maps
    let mut fts_map: HashMap<String, (f64, i64)> = HashMap::new();
    let mut vector_map: HashMap<String, (f64, i64)> = HashMap::new();

    // Normalize BM25 scores to 0-1 range
    let max_bm25 = fts_results
        .iter()
        .map(|r| r.bm25_score)
        .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap_or(1.0);

    for result in fts_results {
        let normalized = if max_bm25 > 0.0 {
            result.bm25_score / max_bm25
        } else {
            0.0
        };
        fts_map.insert(result.thought_id, (normalized, result.created_at));
    }

    for result in vector_results {
        vector_map.insert(result.thought_id, (result.similarity, result.created_at));
    }

    // Get current timestamp
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    // Merge and score all results
    let mut all_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    all_ids.extend(fts_map.keys().cloned());
    all_ids.extend(vector_map.keys().cloned());

    let mut merged: Vec<SearchResult> = all_ids
        .into_iter()
        .map(|id| {
            let (fts_score, created_at_fts) = fts_map.get(&id).copied().unwrap_or((0.0, now_ms));
            let (vector_score, created_at_vec) = vector_map.get(&id).copied().unwrap_or((0.0, now_ms));

            // Use the created_at from whichever source we have
            let created_at = if created_at_fts != now_ms {
                created_at_fts
            } else {
                created_at_vec
            };

            // Calculate time decay
            let age_days = ((now_ms - created_at) as f64) / 86400000.0;
            let time_decay = 1.0 / (1.0 + age_days * 0.01);

            // Calculate final score
            let final_score = if fts_map.contains_key(&id) && vector_map.contains_key(&id) {
                // Both FTS and vector match
                (0.4 * fts_score + 0.6 * vector_score) * time_decay
            } else if fts_map.contains_key(&id) {
                // FTS only
                fts_score * time_decay
            } else {
                // Vector only
                0.6 * vector_score * time_decay
            };

            SearchResult {
                thought_id: id,
                score: final_score,
            }
        })
        .collect();

    // Sort by score descending
    merged.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let total = merged.len() as i64;

    // Apply offset and limit
    let start = offset as usize;
    let end = (start + limit as usize).min(merged.len());
    let paginated = if start < merged.len() {
        merged[start..end].to_vec()
    } else {
        Vec::new()
    };

    (paginated, total)
}

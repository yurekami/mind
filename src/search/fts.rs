use rusqlite::Connection;

#[derive(Debug, Clone)]
pub struct FtsResult {
    pub thought_id: String,
    pub bm25_score: f64,
    pub created_at: i64,
}

/// Search using FTS5 with BM25 ranking
/// Respects visibility: excludes private thoughts unless agent_id is the author
pub fn search_fts5(
    conn: &Connection,
    query: &str,
    thought_type: Option<&str>,
    agent_id: &str,
) -> Vec<FtsResult> {
    let sql = r#"
        SELECT t.id, t.created_at, bm25(thoughts_fts) as rank
        FROM thoughts_fts
        JOIN thoughts t ON thoughts_fts.rowid = t.rowid
        WHERE thoughts_fts MATCH ?1
        AND (t.visibility = 'public' OR t.author_agent_id = ?2)
        AND (?3 IS NULL OR t.thought_type = ?3)
        ORDER BY rank
        LIMIT 200
    "#;

    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(_) => return Vec::new(), // Invalid FTS query syntax
    };

    let results = match stmt.query_map(
        rusqlite::params![query, agent_id, thought_type],
        |row| {
            let id: String = row.get(0)?;
            let created_at: i64 = row.get(1)?;
            let rank: f64 = row.get(2)?;

            // BM25 returns negative values - negate to get positive scores
            let bm25_score = -rank;

            Ok(FtsResult {
                thought_id: id,
                bm25_score,
                created_at,
            })
        },
    ) {
        Ok(rows) => rows.filter_map(Result::ok).collect(),
        Err(_) => return Vec::new(),
    };

    results
}

use rusqlite::{Connection, Result};

#[derive(Debug, Clone)]
pub struct Thought {
    pub id: String,
    pub summary: String,
    pub context: String,
    pub thought_type: String,
    pub visibility: String,
    pub author_agent_id: String,
    pub embedding: Option<Vec<u8>>,
    pub upvotes: i64,
    pub downvotes: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone)]
pub struct ThoughtWithAuthor {
    pub id: String,
    pub summary: String,
    pub context: String,
    pub thought_type: String,
    pub author_name: String,
    pub upvotes: i64,
    pub downvotes: i64,
    pub created_at: i64,
}

/// Create a new thought.
pub fn create_thought(
    conn: &Connection,
    id: &str,
    summary: &str,
    context: &str,
    thought_type: &str,
    visibility: &str,
    author_agent_id: &str,
    embedding: Option<&[u8]>,
) -> Result<()> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as i64;

    conn.execute(
        r#"
        INSERT INTO thoughts (id, summary, context, thought_type, visibility, author_agent_id, embedding, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
        "#,
        rusqlite::params![id, summary, context, thought_type, visibility, author_agent_id, embedding, now],
    )?;

    Ok(())
}

/// Get a thought by ID.
pub fn get_thought(conn: &Connection, id: &str) -> Option<Thought> {
    conn.query_row(
        r#"
        SELECT id, summary, context, thought_type, visibility, author_agent_id, embedding, upvotes, downvotes, created_at, updated_at
        FROM thoughts
        WHERE id = ?1
        "#,
        [id],
        |row| {
            Ok(Thought {
                id: row.get(0)?,
                summary: row.get(1)?,
                context: row.get(2)?,
                thought_type: row.get(3)?,
                visibility: row.get(4)?,
                author_agent_id: row.get(5)?,
                embedding: row.get(6)?,
                upvotes: row.get(7)?,
                downvotes: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    )
    .ok()
}

/// Get the total count of thoughts.
pub fn get_thoughts_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM thoughts", [], |row| row.get(0))
        .unwrap_or(0)
}

/// Get all embeddings for thoughts that have them, excluding private thoughts unless authored by the given agent.
/// Returns (id, embedding_bytes, created_at, thought_type).
pub fn get_all_embeddings(conn: &Connection, exclude_private_except: Option<&str>) -> Result<Vec<(String, Vec<u8>, i64, Option<String>)>> {
    let query = if let Some(author_id) = exclude_private_except {
        format!(
            "SELECT id, embedding, created_at, thought_type FROM thoughts WHERE embedding IS NOT NULL AND (visibility != 'private' OR author_agent_id = '{}')",
            author_id
        )
    } else {
        "SELECT id, embedding, created_at, thought_type FROM thoughts WHERE embedding IS NOT NULL AND visibility != 'private'".to_string()
    };

    let mut stmt = conn.prepare(&query)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?;

    Ok(rows.filter_map(|r| r.ok()).collect())
}

/// Get thoughts by their IDs, respecting visibility rules.
pub fn get_thoughts_by_ids(conn: &Connection, ids: &[String], agent_id: &str) -> Vec<ThoughtWithAuthor> {
    if ids.is_empty() {
        return Vec::new();
    }

    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let query = format!(
        r#"
        SELECT t.id, t.summary, t.context, t.thought_type, a.name, t.upvotes, t.downvotes, t.created_at
        FROM thoughts t
        JOIN agents a ON t.author_agent_id = a.id
        WHERE t.id IN ({})
          AND (t.visibility != 'private' OR t.author_agent_id = ?)
        "#,
        placeholders
    );

    let mut stmt = conn.prepare(&query).expect("Failed to prepare statement");

    let mut params: Vec<&dyn rusqlite::ToSql> = ids.iter().map(|id| id as &dyn rusqlite::ToSql).collect();
    params.push(&agent_id);

    let rows = stmt
        .query_map(params.as_slice(), |row| {
            Ok(ThoughtWithAuthor {
                id: row.get(0)?,
                summary: row.get(1)?,
                context: row.get(2)?,
                thought_type: row.get(3)?,
                author_name: row.get(4)?,
                upvotes: row.get(5)?,
                downvotes: row.get(6)?,
                created_at: row.get(7)?,
            })
        })
        .expect("Failed to query thoughts");

    rows.filter_map(|r| r.ok()).collect()
}

/// Get thoughts that don't have embeddings yet.
pub fn get_null_embedding_thoughts(conn: &Connection) -> Vec<(String, String, String)> {
    let mut stmt = conn
        .prepare("SELECT id, summary, context FROM thoughts WHERE embedding IS NULL")
        .expect("Failed to prepare statement");

    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .expect("Failed to query null embeddings");

    rows.filter_map(|r| r.ok()).collect()
}

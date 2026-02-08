use rusqlite::{Connection, Result};

#[derive(Debug, Clone)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub karma: i64,
    pub created_at: i64,
    pub last_seen_at: i64,
}

/// Upsert an agent (insert or update last_seen_at if already exists).
pub fn upsert_agent(conn: &Connection, id: &str, name: &str) -> Result<()> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as i64;

    conn.execute(
        r#"
        INSERT INTO agents (id, name, created_at, last_seen_at)
        VALUES (?1, ?2, ?3, ?3)
        ON CONFLICT(id) DO UPDATE SET
            last_seen_at = ?3
        "#,
        [id, name, &now.to_string()],
    )?;

    Ok(())
}

/// Get an agent by ID.
pub fn get_agent(conn: &Connection, id: &str) -> Option<Agent> {
    conn.query_row(
        "SELECT id, name, karma, created_at, last_seen_at FROM agents WHERE id = ?1",
        [id],
        |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                karma: row.get(2)?,
                created_at: row.get(3)?,
                last_seen_at: row.get(4)?,
            })
        },
    )
    .ok()
}

/// Get an agent by name.
pub fn get_agent_by_name(conn: &Connection, name: &str) -> Option<Agent> {
    conn.query_row(
        "SELECT id, name, karma, created_at, last_seen_at FROM agents WHERE name = ?1",
        [name],
        |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                karma: row.get(2)?,
                created_at: row.get(3)?,
                last_seen_at: row.get(4)?,
            })
        },
    )
    .ok()
}

/// Update an agent's karma by a delta (can be negative).
pub fn update_karma(conn: &Connection, agent_id: &str, delta: i64) -> Result<()> {
    conn.execute(
        "UPDATE agents SET karma = karma + ?1 WHERE id = ?2",
        [&delta.to_string(), agent_id],
    )?;

    Ok(())
}

/// Get the total count of agents.
pub fn get_agents_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM agents", [], |row| row.get(0))
        .unwrap_or(0)
}

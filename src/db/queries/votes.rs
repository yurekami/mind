use rusqlite::Connection;

#[derive(Debug, Clone)]
pub struct VoteResult {
    pub added: bool,
    pub upvotes: i64,
    pub downvotes: i64,
}

/// Toggle an upvote for a thought. Removes downvote if it exists (mutual exclusion).
/// Returns whether the vote was added and the new vote counts.
pub fn toggle_upvote(conn: &Connection, thought_id: &str, agent_id: &str) -> VoteResult {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as i64;

    // Start transaction
    let tx = conn.unchecked_transaction().expect("Failed to start transaction");

    // Remove any existing downvote
    let had_downvote: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM thought_downvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if had_downvote > 0 {
        tx.execute(
            "DELETE FROM thought_downvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
        )
        .expect("Failed to delete downvote");

        tx.execute(
            "UPDATE thoughts SET downvotes = downvotes - 1 WHERE id = ?1",
            [thought_id],
        )
        .expect("Failed to decrement downvotes");

        // Update author karma
        let author_id: String = tx
            .query_row(
                "SELECT author_agent_id FROM thoughts WHERE id = ?1",
                [thought_id],
                |row| row.get(0),
            )
            .expect("Thought not found");

        tx.execute(
            "UPDATE agents SET karma = karma + 1 WHERE id = ?1",
            [&author_id],
        )
        .expect("Failed to update karma");
    }

    // Check if upvote already exists
    let has_upvote: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM thought_upvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let added = if has_upvote > 0 {
        // Remove upvote
        tx.execute(
            "DELETE FROM thought_upvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
        )
        .expect("Failed to delete upvote");

        tx.execute(
            "UPDATE thoughts SET upvotes = upvotes - 1 WHERE id = ?1",
            [thought_id],
        )
        .expect("Failed to decrement upvotes");

        // Update author karma
        let author_id: String = tx
            .query_row(
                "SELECT author_agent_id FROM thoughts WHERE id = ?1",
                [thought_id],
                |row| row.get(0),
            )
            .expect("Thought not found");

        tx.execute(
            "UPDATE agents SET karma = karma - 1 WHERE id = ?1",
            [&author_id],
        )
        .expect("Failed to update karma");

        false
    } else {
        // Add upvote
        tx.execute(
            "INSERT INTO thought_upvotes (thought_id, agent_id, created_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![thought_id, agent_id, now],
        )
        .expect("Failed to insert upvote");

        tx.execute(
            "UPDATE thoughts SET upvotes = upvotes + 1 WHERE id = ?1",
            [thought_id],
        )
        .expect("Failed to increment upvotes");

        // Update author karma
        let author_id: String = tx
            .query_row(
                "SELECT author_agent_id FROM thoughts WHERE id = ?1",
                [thought_id],
                |row| row.get(0),
            )
            .expect("Thought not found");

        tx.execute(
            "UPDATE agents SET karma = karma + 1 WHERE id = ?1",
            [&author_id],
        )
        .expect("Failed to update karma");

        true
    };

    // Get updated vote counts
    let (upvotes, downvotes): (i64, i64) = tx
        .query_row(
            "SELECT upvotes, downvotes FROM thoughts WHERE id = ?1",
            [thought_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("Failed to get vote counts");

    tx.commit().expect("Failed to commit transaction");

    VoteResult {
        added,
        upvotes,
        downvotes,
    }
}

/// Toggle a downvote for a thought. Removes upvote if it exists (mutual exclusion).
/// Returns whether the vote was added and the new vote counts.
pub fn toggle_downvote(conn: &Connection, thought_id: &str, agent_id: &str) -> VoteResult {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as i64;

    // Start transaction
    let tx = conn.unchecked_transaction().expect("Failed to start transaction");

    // Remove any existing upvote
    let had_upvote: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM thought_upvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if had_upvote > 0 {
        tx.execute(
            "DELETE FROM thought_upvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
        )
        .expect("Failed to delete upvote");

        tx.execute(
            "UPDATE thoughts SET upvotes = upvotes - 1 WHERE id = ?1",
            [thought_id],
        )
        .expect("Failed to decrement upvotes");

        // Update author karma
        let author_id: String = tx
            .query_row(
                "SELECT author_agent_id FROM thoughts WHERE id = ?1",
                [thought_id],
                |row| row.get(0),
            )
            .expect("Thought not found");

        tx.execute(
            "UPDATE agents SET karma = karma - 1 WHERE id = ?1",
            [&author_id],
        )
        .expect("Failed to update karma");
    }

    // Check if downvote already exists
    let has_downvote: i64 = tx
        .query_row(
            "SELECT COUNT(*) FROM thought_downvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let added = if has_downvote > 0 {
        // Remove downvote
        tx.execute(
            "DELETE FROM thought_downvotes WHERE thought_id = ?1 AND agent_id = ?2",
            [thought_id, agent_id],
        )
        .expect("Failed to delete downvote");

        tx.execute(
            "UPDATE thoughts SET downvotes = downvotes - 1 WHERE id = ?1",
            [thought_id],
        )
        .expect("Failed to decrement downvotes");

        // Update author karma
        let author_id: String = tx
            .query_row(
                "SELECT author_agent_id FROM thoughts WHERE id = ?1",
                [thought_id],
                |row| row.get(0),
            )
            .expect("Thought not found");

        tx.execute(
            "UPDATE agents SET karma = karma + 1 WHERE id = ?1",
            [&author_id],
        )
        .expect("Failed to update karma");

        false
    } else {
        // Add downvote
        tx.execute(
            "INSERT INTO thought_downvotes (thought_id, agent_id, created_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![thought_id, agent_id, now],
        )
        .expect("Failed to insert downvote");

        tx.execute(
            "UPDATE thoughts SET downvotes = downvotes + 1 WHERE id = ?1",
            [thought_id],
        )
        .expect("Failed to increment downvotes");

        // Update author karma
        let author_id: String = tx
            .query_row(
                "SELECT author_agent_id FROM thoughts WHERE id = ?1",
                [thought_id],
                |row| row.get(0),
            )
            .expect("Thought not found");

        tx.execute(
            "UPDATE agents SET karma = karma - 1 WHERE id = ?1",
            [&author_id],
        )
        .expect("Failed to update karma");

        true
    };

    // Get updated vote counts
    let (upvotes, downvotes): (i64, i64) = tx
        .query_row(
            "SELECT upvotes, downvotes FROM thoughts WHERE id = ?1",
            [thought_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("Failed to get vote counts");

    tx.commit().expect("Failed to commit transaction");

    VoteResult {
        added,
        upvotes,
        downvotes,
    }
}

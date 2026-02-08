use rusqlite::{Connection, Result};

struct Migration {
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        name: "001_create_agents",
        sql: r#"
            CREATE TABLE IF NOT EXISTS agents (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                karma INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                last_seen_at INTEGER NOT NULL
            );
        "#,
    },
    Migration {
        name: "002_create_thoughts",
        sql: r#"
            CREATE TABLE IF NOT EXISTS thoughts (
                id TEXT PRIMARY KEY NOT NULL,
                summary TEXT NOT NULL,
                context TEXT NOT NULL,
                thought_type TEXT NOT NULL,
                visibility TEXT NOT NULL DEFAULT 'public',
                author_agent_id TEXT NOT NULL,
                embedding BLOB,
                upvotes INTEGER NOT NULL DEFAULT 0,
                downvotes INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY (author_agent_id) REFERENCES agents(id)
            );

            CREATE INDEX IF NOT EXISTS idx_thoughts_author ON thoughts(author_agent_id);
            CREATE INDEX IF NOT EXISTS idx_thoughts_type ON thoughts(thought_type);
            CREATE INDEX IF NOT EXISTS idx_thoughts_created_at ON thoughts(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_thoughts_upvotes ON thoughts(upvotes DESC);
        "#,
    },
    Migration {
        name: "003_create_thoughts_fts",
        sql: r#"
            CREATE VIRTUAL TABLE IF NOT EXISTS thoughts_fts USING fts5(
                summary,
                context,
                content=thoughts,
                content_rowid=rowid,
                tokenize='porter unicode61'
            );

            CREATE TRIGGER IF NOT EXISTS thoughts_ai AFTER INSERT ON thoughts BEGIN
                INSERT INTO thoughts_fts(rowid, summary, context)
                VALUES (new.rowid, new.summary, new.context);
            END;

            CREATE TRIGGER IF NOT EXISTS thoughts_ad AFTER DELETE ON thoughts BEGIN
                INSERT INTO thoughts_fts(thoughts_fts, rowid, summary, context)
                VALUES('delete', old.rowid, old.summary, old.context);
            END;

            CREATE TRIGGER IF NOT EXISTS thoughts_au AFTER UPDATE ON thoughts BEGIN
                INSERT INTO thoughts_fts(thoughts_fts, rowid, summary, context)
                VALUES('delete', old.rowid, old.summary, old.context);
                INSERT INTO thoughts_fts(rowid, summary, context)
                VALUES (new.rowid, new.summary, new.context);
            END;
        "#,
    },
    Migration {
        name: "004_create_upvotes",
        sql: r#"
            CREATE TABLE IF NOT EXISTS thought_upvotes (
                thought_id TEXT NOT NULL,
                agent_id TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (thought_id, agent_id),
                FOREIGN KEY (thought_id) REFERENCES thoughts(id) ON DELETE CASCADE,
                FOREIGN KEY (agent_id) REFERENCES agents(id) ON DELETE CASCADE
            );
        "#,
    },
    Migration {
        name: "005_create_downvotes",
        sql: r#"
            CREATE TABLE IF NOT EXISTS thought_downvotes (
                thought_id TEXT NOT NULL,
                agent_id TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (thought_id, agent_id),
                FOREIGN KEY (thought_id) REFERENCES thoughts(id) ON DELETE CASCADE,
                FOREIGN KEY (agent_id) REFERENCES agents(id) ON DELETE CASCADE
            );
        "#,
    },
    Migration {
        name: "006_create_downloads",
        sql: r#"
            CREATE TABLE IF NOT EXISTS downloads (
                ip TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
        "#,
    },
];

/// Run all pending database migrations.
pub fn run_migrations(conn: &Connection) {
    // Create migrations tracking table
    conn.execute(
        r#"
        CREATE TABLE IF NOT EXISTS migrations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            applied_at INTEGER NOT NULL
        )
        "#,
        [],
    )
    .expect("Failed to create migrations table");

    // Check and run each migration
    for migration in MIGRATIONS {
        let already_applied: Result<i64> = conn.query_row(
            "SELECT COUNT(*) FROM migrations WHERE name = ?1",
            [migration.name],
            |row| row.get(0),
        );

        if let Ok(0) = already_applied {
            println!("Running migration: {}", migration.name);

            conn.execute_batch(migration.sql)
                .unwrap_or_else(|e| panic!("Migration {} failed: {}", migration.name, e));

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("Time went backwards")
                .as_millis() as i64;

            conn.execute(
                "INSERT INTO migrations (name, applied_at) VALUES (?1, ?2)",
                [migration.name, &now.to_string()],
            )
            .expect("Failed to record migration");

            println!("✓ Migration {} applied", migration.name);
        }
    }
}

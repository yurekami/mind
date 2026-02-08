use rusqlite::Connection;
use std::fs;
use std::path::Path;

pub mod schema;
pub mod queries;

/// Initialize the database with the given configuration.
/// Creates the data directory if it doesn't exist, opens the database,
/// configures SQLite settings, and runs migrations.
pub fn init_db(config: &crate::config::Config) -> Result<Connection, rusqlite::Error> {
    let data_dir = Path::new(&config.data_dir);

    // Create data directory if it doesn't exist
    if !data_dir.exists() {
        fs::create_dir_all(data_dir)
            .expect("Failed to create data directory");
    }

    // Open SQLite database
    let db_path = data_dir.join("mind.db");
    let conn = Connection::open(&db_path)?;

    // Enable foreign keys
    conn.pragma_update(None, "foreign_keys", "ON")?;

    // Enable WAL mode for better concurrent reads
    conn.pragma_update(None, "journal_mode", "WAL")?;

    // Run migrations
    schema::run_migrations(&conn);

    Ok(conn)
}

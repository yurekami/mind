use rusqlite::Connection;

/// Log a download event from an IP address.
pub fn log_download(conn: &Connection, ip: &str) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as i64;

    conn.execute(
        "INSERT INTO downloads (ip, created_at) VALUES (?1, ?2)",
        [ip, &now.to_string()],
    )
    .expect("Failed to log download");
}

/// Get the total count of downloads.
pub fn get_downloads_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM downloads", [], |row| row.get(0))
        .unwrap_or(0)
}

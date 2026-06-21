//! `finch-store` — SQLite-backed disk cache and the home of *memory discipline*.
//!
//! Phase 2 deliverable. The guiding rule (baked in from the start, not bolted
//! on later): **almost nothing stays resident**. Guilds/channels/read-state are
//! small and cached; messages keep only a window around what's on screen;
//! members/emoji are LRU-bounded and evicted to SQLite under pressure.
//!
//! This module currently provides schema bootstrap so the rest of the
//! workspace can open a real database; the typed accessors land in Phase 2.

use rusqlite::Connection;

mod schema;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

/// The on-disk cache handle.
pub struct Store {
    conn: Connection,
}

impl Store {
    /// Open (and migrate) the cache at `path`.
    pub fn open(path: &str) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// Open an ephemeral in-memory cache — used by tests.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        // WAL keeps reads cheap while a single writer streams updates.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(schema::SCHEMA)?;
        Ok(Self { conn })
    }

    /// Escape hatch for early development.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_bootstraps() {
        let store = Store::open_in_memory().expect("open in-memory store");
        let count: i64 = store
            .connection()
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table'",
                [],
                |row| row.get(0),
            )
            .expect("query table count");
        assert!(count >= 5, "expected the core tables to be created");
    }
}

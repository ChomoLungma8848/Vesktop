//! Initial cache schema. Kept intentionally small — this is a *cache*, not a
//! source of truth, and message rows are pruned to a window per channel.

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS guilds (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    icon        TEXT,
    position    INTEGER
);

CREATE TABLE IF NOT EXISTS channels (
    id          TEXT PRIMARY KEY,
    guild_id    TEXT,
    name        TEXT,
    kind        INTEGER NOT NULL,
    position    INTEGER
);

CREATE TABLE IF NOT EXISTS users (
    id           TEXT PRIMARY KEY,
    username     TEXT NOT NULL,
    global_name  TEXT,
    avatar       TEXT,
    -- LRU bookkeeping for memory discipline: evict least-recently-touched.
    last_seen    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS messages (
    id          TEXT PRIMARY KEY,
    channel_id  TEXT NOT NULL,
    author_id   TEXT NOT NULL,
    content     TEXT,
    created_at  INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_messages_channel ON messages(channel_id, created_at);

CREATE TABLE IF NOT EXISTS read_state (
    channel_id      TEXT PRIMARY KEY,
    last_message_id TEXT,
    mention_count   INTEGER NOT NULL DEFAULT 0
);
"#;

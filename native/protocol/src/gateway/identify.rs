//! User-account IDENTIFY / RESUME payload construction.
//!
//! ⚠️ This is the most fingerprint-sensitive code in the project. The user
//! gateway expects the **browser** `properties`/superproperties shape — which
//! is *not* the bot shape twilight emits. Discord cross-checks these against
//! the REST `User-Agent` and rotates `client_build_number` over time, so these
//! values drift and must be kept current. Treat the constants below as a
//! starting point to verify in Phase 1, not gospel.

use serde_json::{json, Value};

/// Bumps over time. When IDENTIFY starts being rejected, refresh this from a
/// current web client build.
const CLIENT_BUILD_NUMBER: u64 = 9999;

/// Browser superproperties. Kept consistent with [`crate::rest::USER_AGENT`].
pub fn properties() -> Value {
    json!({
        "os": "Linux",
        "browser": "Firefox",
        "device": "",
        "system_locale": "en-US",
        "browser_user_agent": crate::rest::USER_AGENT,
        "browser_version": "128.0",
        "os_version": "",
        "referrer": "",
        "referring_domain": "",
        "referrer_current": "",
        "referring_domain_current": "",
        "release_channel": "stable",
        "client_build_number": CLIENT_BUILD_NUMBER,
        "client_event_source": Value::Null,
    })
}

/// op 2 — IDENTIFY, user-account shaped.
pub fn identify(token: &str) -> Value {
    json!({
        "op": super::opcode::IDENTIFY,
        "d": {
            "token": token,
            // User-client capabilities bitfield (drifts with the web build).
            "capabilities": 16381,
            "properties": properties(),
            "presence": {
                "status": "online",
                "since": 0,
                "activities": [],
                "afk": false
            },
            "compress": false,
            "client_state": {
                "guild_versions": {},
                "highest_last_message_id": "0",
                "read_state_version": 0,
                "user_guild_settings_version": -1,
                "user_settings_version": -1,
                "private_channels_version": "0",
                "api_code_version": 0
            }
        }
    })
}

/// op 6 — RESUME.
pub fn resume(token: &str, session_id: &str, seq: u64) -> Value {
    json!({
        "op": super::opcode::RESUME,
        "d": {
            "token": token,
            "session_id": session_id,
            "seq": seq
        }
    })
}

/// op 1 — HEARTBEAT, carrying the last sequence number (or null).
pub fn heartbeat(seq: Option<u64>) -> Value {
    json!({ "op": super::opcode::HEARTBEAT, "d": seq })
}

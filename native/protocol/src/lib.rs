//! `finch-protocol` — the layer that actually talks to Discord.
//!
//! Two halves:
//! - [`rest`]: a thin reqwest wrapper authenticated with a **user token**
//!   (raw token, no `Bot ` prefix).
//! - [`gateway`]: a `zlib-stream` WebSocket client that performs the
//!   user-account HELLO → IDENTIFY → heartbeat → READY handshake and survives
//!   RECONNECT / INVALID_SESSION via RESUME.
//!
//! ## ⚠️ Terms-of-Service warning
//! Driving the Gateway/REST with a *user* token is a "self-bot" and violates
//! Discord's ToS. It carries a real account-ban risk. **Only ever point this at
//! a disposable alt account.** This is the single biggest project risk and the
//! reason Phase 1 is headless and isolated — prove (or disprove) viability
//! before building anything on top of it.

// `reqwest::Error` is bulky, which makes `ProtocolError` a large `Err` variant.
// These are top-level fallible operations, not hot paths, so size is a non-issue.
#![allow(clippy::result_large_err)]

pub mod error;
pub mod gateway;
pub mod model;
pub mod rest;

pub use error::ProtocolError;
pub use gateway::{Event, GatewayHandle};
pub use rest::RestClient;

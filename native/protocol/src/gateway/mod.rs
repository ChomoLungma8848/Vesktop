//! User-account Gateway client: HELLO → IDENTIFY → heartbeat → READY, with
//! sequence tracking and RESUME-based reconnection over `zlib-stream`.

mod connection;
mod identify;
mod inflater;
pub mod opcode;

use serde_json::Value;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::model::Message;

/// High-level events emitted by the gateway loop. The future event bus
/// (Phase 2) is the single consumer of these; in Phase 1 the PoC binary
/// consumes them directly.
#[derive(Debug)]
pub enum Event {
    /// Connection authenticated. `user` is the raw `READY.user` object.
    Ready { session_id: String, user: Value },
    /// A dropped session was successfully resumed (no missed events).
    Resumed,
    /// Live `MESSAGE_CREATE`.
    MessageCreate(Box<Message>),
    /// Any other dispatch, passed through by type name for now.
    Dispatch { kind: String, data: Value },
    /// The socket dropped; the loop is attempting to reconnect/resume.
    Reconnecting,
}

/// Owns the background gateway task. Dropping it (or calling [`Self::abort`])
/// tears the connection down.
pub struct GatewayHandle {
    task: JoinHandle<()>,
}

impl GatewayHandle {
    pub fn abort(&self) {
        self.task.abort();
    }
}

impl Drop for GatewayHandle {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Spawn the gateway. Returns a handle plus the event receiver.
///
/// The loop runs until a fatal error (e.g. 4004 bad token) or the handle is
/// dropped; transient drops are resumed transparently.
pub fn connect(token: String) -> (GatewayHandle, mpsc::Receiver<Event>) {
    let (tx, rx) = mpsc::channel(256);
    let task = tokio::spawn(async move {
        if let Err(err) = connection::run(token, tx).await {
            tracing::error!(%err, "gateway loop terminated");
        }
    });
    (GatewayHandle { task }, rx)
}

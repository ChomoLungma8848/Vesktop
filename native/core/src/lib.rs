//! `finch-core` — application state and the **typed event bus**.
//!
//! This is the central seam of the whole architecture (Phase 2). The data flow
//! is one-directional and everyone meets here:
//!
//! ```text
//!   gateway Event ──▶ [reducer updates state] ──▶ AppEvent broadcast
//!                                                      │
//!                              ┌───────────────────────┼───────────────────┐
//!                              ▼                        ▼                   ▼
//!                             UI                    plugins            (future)
//! ```
//!
//! Both the GTK UI (Phase 3) and the plugin host (Phase 5) `subscribe()` to the
//! same [`AppEvent`] stream and issue [`Action`]s back. Designing this *before*
//! the UI is deliberate: it keeps the view and plugins decoupled from the wire
//! protocol.

use tokio::sync::broadcast;

pub use finch_protocol::model;

/// High-level, UI-facing events emitted after state has been updated. (A thin
/// projection over [`finch_protocol::Event`]; richer variants arrive in Phase 2
/// as the state model fills in.)
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// Session is live; the account is identified.
    Connected { session_id: String },
    /// Connectivity dropped; the protocol layer is resuming.
    Reconnecting,
    /// A new message landed in a channel.
    MessageReceived {
        channel_id: String,
        author: String,
        content: String,
    },
}

/// Intents the UI/plugins send *down* toward Discord. Carried out by the
/// protocol layer; enumerated here so the plugin API surface (Phase 5) has a
/// stable vocabulary.
#[derive(Debug, Clone)]
pub enum Action {
    SendMessage { channel_id: String, content: String },
    SelectChannel { channel_id: String },
}

/// Fan-out hub. Clone the bus to hand out [`subscribe`](Bus::subscribe)rs.
#[derive(Clone)]
pub struct Bus {
    events: broadcast::Sender<AppEvent>,
}

impl Bus {
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(1024);
        Self { events }
    }

    /// Get a receiver for the [`AppEvent`] stream.
    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.events.subscribe()
    }

    /// Publish an event to all subscribers.
    pub fn publish(&self, event: AppEvent) {
        // Err only means "no subscribers yet" — fine to drop.
        let _ = self.events.send(event);
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

/// Translate a raw protocol event into an [`AppEvent`] and publish it. The full
/// reducer (which also mutates `AppState`/the store) lands in Phase 2; this
/// bridge proves the seam end-to-end today.
pub fn forward(bus: &Bus, event: finch_protocol::Event) {
    use finch_protocol::Event as P;
    match event {
        P::Ready { session_id, .. } => bus.publish(AppEvent::Connected { session_id }),
        P::Resumed | P::Reconnecting => bus.publish(AppEvent::Reconnecting),
        P::MessageCreate(message) => bus.publish(AppEvent::MessageReceived {
            channel_id: message.channel_id.to_string(),
            author: message.author.display_name().to_string(),
            content: message.content,
        }),
        P::Dispatch { .. } => {}
    }
}

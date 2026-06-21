//! `finch-ui` — the GTK4 + libadwaita front-end (Phase 3).
//!
//! Planned shape: a three-pane window (guild rail, channel list, and a message
//! view with composer), a **virtualised** message list so history is never
//! held in memory, a minimal Markdown → GTK widget mapper (bold/italic/code/
//! links/mentions to start), and scroll-to-load history. Everything is wired to
//! the [`finch_core::Bus`]; the view holds no protocol knowledge.
//!
//! This is a placeholder until the GTK stack is enabled (see `Cargo.toml`).
//! It compiles in headless CI so the rest of the workspace stays green.

use finch_core::{Action, AppEvent, Bus};

/// Marker for the future application window. In Phase 3 this owns the GTK
/// `ApplicationWindow` and the three panes.
pub struct AppWindow {
    _bus: Bus,
}

impl AppWindow {
    pub fn new(bus: Bus) -> Self {
        Self { _bus: bus }
    }

    /// Apply an event to the view. (Phase 3: update the relevant pane/list.)
    pub fn on_event(&mut self, _event: AppEvent) {}

    /// Emit a user action toward the core. (Phase 3: composer submit, etc.)
    pub fn dispatch(&self, _action: Action) {}
}

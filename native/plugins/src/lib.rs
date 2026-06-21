//! `finch-plugins` — the plugin host (Phase 5).
//!
//! The host API surface is three things, all anchored on the Phase 2 seam:
//!
//! 1. **Events** — plugins subscribe to the same [`finch_core::AppEvent`] bus.
//! 2. **Actions** — plugins emit [`finch_core::Action`]s (send/edit/fetch/navigate).
//! 3. **UI extension slots** — declarative mount points on the widget tree,
//!    context-menu contributions, and settings pages (defined alongside Phase 3).
//!
//! Mechanism (WASM via extism or wasmtime+WIT, optional Lua) is selected in
//! Phase 5; this trait pins the host-side contract so reference plugins
//! (custom-status / message-logger / accent-widget) have something to target.

use finch_core::{Action, AppEvent};

/// Static metadata a plugin advertises to the host.
#[derive(Debug, Clone)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
}

/// What a plugin can ask the host to do in response to an event.
pub enum HostCall {
    /// Perform an app action (send a message, navigate, …).
    Dispatch(Action),
}

/// Host-side contract every loaded plugin implements (natively, or via a WASM
/// shim once the runtime is chosen).
pub trait Plugin: Send {
    fn manifest(&self) -> &PluginManifest;

    /// Called for each app event the plugin is subscribed to. Returns any host
    /// calls the plugin wants performed.
    fn on_event(&mut self, event: &AppEvent) -> Vec<HostCall>;
}

/// Owns loaded plugins and routes events to them.
#[derive(Default)]
pub struct PluginHost {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginHost {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        tracing::info!(id = %plugin.manifest().id, "registered plugin");
        self.plugins.push(plugin);
    }

    /// Fan an event out to every plugin, collecting the host calls they request.
    pub fn dispatch(&mut self, event: &AppEvent) -> Vec<HostCall> {
        self.plugins
            .iter_mut()
            .flat_map(|p| p.on_event(event))
            .collect()
    }
}

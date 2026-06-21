//! Lean models for the PoC.
//!
//! We **reuse twilight-model's snowflake types** ([`Id`]) so IDs are strongly
//! typed from day one, but deliberately keep our own small payload structs for
//! the parts where the *user* gateway diverges from the bot gateway twilight
//! was built for. As the client grows, richer twilight model types can be
//! swapped in field-by-field where they deserialize cleanly.

use serde::Deserialize;
pub use twilight_model;
use twilight_model::id::{
    marker::{ChannelMarker, GuildMarker, MessageMarker, UserMarker},
    Id,
};

/// Minimal author shape carried on `MESSAGE_CREATE`.
#[derive(Debug, Clone, Deserialize)]
pub struct PartialUser {
    pub id: Id<UserMarker>,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub global_name: Option<String>,
    #[serde(default)]
    pub bot: bool,
}

impl PartialUser {
    /// Display name preference: global name → username.
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}

/// Just enough of a message to prove live receive in Phase 1.
#[derive(Debug, Clone, Deserialize)]
pub struct Message {
    pub id: Id<MessageMarker>,
    pub channel_id: Id<ChannelMarker>,
    #[serde(default)]
    pub guild_id: Option<Id<GuildMarker>>,
    #[serde(default)]
    pub content: String,
    pub author: PartialUser,
}

//! Discord Gateway opcodes (v10).

pub const DISPATCH: u8 = 0;
pub const HEARTBEAT: u8 = 1;
pub const IDENTIFY: u8 = 2;
pub const PRESENCE_UPDATE: u8 = 3;
pub const VOICE_STATE_UPDATE: u8 = 4;
pub const RESUME: u8 = 6;
pub const RECONNECT: u8 = 7;
pub const REQUEST_GUILD_MEMBERS: u8 = 8;
pub const INVALID_SESSION: u8 = 9;
pub const HELLO: u8 = 10;
pub const HEARTBEAT_ACK: u8 = 11;
/// Lazy guild subscription — needed to receive members/presence/typing for
/// large guilds without `GUILD_MEMBERS`. (Phase 1 "landmine"; wired up later.)
pub const GUILD_SUBSCRIPTIONS: u8 = 14;

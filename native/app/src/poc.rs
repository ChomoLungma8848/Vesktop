//! Phase 1 — headless protocol Proof of Concept.
//!
//! This single binary is the project's **go/no-go gate**. Before any UI exists,
//! it proves that a *user account* can:
//!   1. authenticate over REST (`GET /users/@me`, `GET /users/@me/guilds`),
//!   2. complete the Gateway handshake (HELLO → IDENTIFY → heartbeat → READY),
//!   3. receive live `MESSAGE_CREATE`s, and
//!   4. send a message (`POST /channels/{id}/messages`).
//!
//! If user-account Gateway access is blocked or instantly banned, we find out
//! *here* — cheaply — instead of after building a client on top of it.
//!
//! ## ⚠️ Use a disposable ALT account only
//! This is a self-bot and violates Discord's ToS. Never point it at an account
//! you care about.
//!
//! ## Run
//! ```text
//! export DISCORD_TOKEN="<alt-account user token>"
//! # optional one-shot send to verify outbound:
//! export POC_SEND_CHANNEL="<channel id>"
//! export POC_SEND_CONTENT="hello from finch"
//! cargo run -p finch-app --bin finch-poc
//! ```

use std::env;

use anyhow::Context;
use finch_protocol::{gateway, RestClient};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_tracing();

    let token = env::var("DISCORD_TOKEN")
        .context("set DISCORD_TOKEN to an ALT-account user token (never your real account)")?;

    // ── 1. REST checks ──────────────────────────────────────────────────────
    let rest = RestClient::new(&token)?;

    match rest.current_user().await {
        Ok(user) => tracing::info!(
            "GET /users/@me -> {} (id {})",
            user["username"].as_str().unwrap_or("?"),
            user["id"].as_str().unwrap_or("?"),
        ),
        Err(err) => tracing::error!(%err, "GET /users/@me failed"),
    }

    match rest.my_guilds().await {
        Ok(guilds) => tracing::info!(
            "GET /users/@me/guilds -> {} guild(s)",
            guilds.as_array().map_or(0, Vec::len)
        ),
        Err(err) => tracing::error!(%err, "GET /users/@me/guilds failed"),
    }

    // ── 2. Optional outbound send ───────────────────────────────────────────
    if let (Ok(channel), Ok(content)) = (env::var("POC_SEND_CHANNEL"), env::var("POC_SEND_CONTENT"))
    {
        match rest.create_message(&channel, &content).await {
            Ok(msg) => tracing::info!("sent message id {}", msg["id"].as_str().unwrap_or("?")),
            Err(err) => tracing::error!(%err, "send failed"),
        }
    }

    // ── 3. Gateway: receive live events ─────────────────────────────────────
    let (_handle, mut events) = gateway::connect(token);
    tracing::info!("gateway connecting; press Ctrl-C to quit");

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("shutting down");
                break;
            }
            event = events.recv() => {
                let Some(event) = event else { break };
                match event {
                    gateway::Event::Ready { session_id, user } => tracing::info!(
                        "READY as {} (session {})",
                        user["username"].as_str().unwrap_or("?"),
                        session_id,
                    ),
                    gateway::Event::Resumed => tracing::info!("RESUMED"),
                    gateway::Event::Reconnecting => tracing::warn!("reconnecting…"),
                    gateway::Event::MessageCreate(message) => {
                        let where_ = message
                            .guild_id
                            .map(|g| format!("guild {g}"))
                            .unwrap_or_else(|| "DM".to_string());
                        println!(
                            "[{where_} #{}] {}: {}",
                            message.channel_id,
                            message.author.display_name(),
                            message.content,
                        );
                    }
                    gateway::Event::Dispatch { kind, .. } => tracing::debug!(%kind, "dispatch"),
                }
            }
        }
    }

    Ok(())
}

fn init_tracing() {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer())
        .init();
}

//! The reconnecting gateway event loop.

use std::time::{Duration, SystemTime};

use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::{interval_at, Instant, MissedTickBehavior};
use tokio_tungstenite::tungstenite::Message as WsMessage;

use super::inflater::Inflater;
use super::{identify, opcode, Event};
use crate::error::ProtocolError;
use crate::model::Message;

const DEFAULT_GATEWAY: &str = "wss://gateway.discord.gg/?v=10&encoding=json&compress=zlib-stream";

/// What to do after a connection ends.
enum Outcome {
    /// Reconnect and RESUME the existing session.
    Resume,
    /// Session is dead; reconnect and IDENTIFY fresh.
    Reidentify,
}

/// State we need to resume a dropped session.
struct Session {
    id: String,
    seq: u64,
    resume_url: String,
}

/// Raw gateway frame envelope.
#[derive(Deserialize)]
struct Payload {
    op: u8,
    #[serde(default)]
    s: Option<u64>,
    #[serde(default)]
    t: Option<String>,
    #[serde(default)]
    d: Value,
}

/// Top-level loop: connect, run until the socket ends, then decide whether to
/// resume or re-identify, with exponential backoff on hard errors.
pub async fn run(token: String, tx: mpsc::Sender<Event>) -> Result<(), ProtocolError> {
    let mut session: Option<Session> = None;
    let mut backoff = 1u64;

    loop {
        let resuming = session.is_some();
        let url = session
            .as_ref()
            .map(|s| s.resume_url.clone())
            .unwrap_or_else(|| DEFAULT_GATEWAY.to_string());

        match connect_once(&token, &url, &mut session, &tx, resuming).await {
            Ok(Outcome::Resume) => {
                backoff = 1;
                let _ = tx.send(Event::Reconnecting).await;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Ok(Outcome::Reidentify) => {
                backoff = 1;
                session = None;
                let _ = tx.send(Event::Reconnecting).await;
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
            Err(err @ ProtocolError::FatalClose { .. }) => return Err(err),
            Err(err) => {
                tracing::warn!(%err, backoff, "gateway error; retrying");
                let _ = tx.send(Event::Reconnecting).await;
                tokio::time::sleep(Duration::from_secs(backoff)).await;
                backoff = (backoff * 2).min(60);
                // Keep `session` so the retry attempts a RESUME.
            }
        }
    }
}

async fn connect_once(
    token: &str,
    url: &str,
    session: &mut Option<Session>,
    tx: &mpsc::Sender<Event>,
    resuming: bool,
) -> Result<Outcome, ProtocolError> {
    tracing::info!(resuming, "connecting to gateway");
    let (ws, _) = tokio_tungstenite::connect_async(url).await?;
    let (mut write, mut read) = ws.split();
    let mut inflater = Inflater::new();

    // Placeholder heartbeat timer; replaced for real once HELLO arrives.
    let mut heartbeat = interval_at(
        Instant::now() + Duration::from_secs(3600),
        Duration::from_secs(3600),
    );
    heartbeat.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut hb_started = false;
    let mut awaiting_ack = false;

    loop {
        tokio::select! {
            _ = heartbeat.tick(), if hb_started => {
                if awaiting_ack {
                    // Zombied connection: last heartbeat never ACKed.
                    tracing::warn!("heartbeat not acknowledged; resuming");
                    return Ok(Outcome::Resume);
                }
                let seq = session.as_ref().map(|s| s.seq);
                send(&mut write, &identify::heartbeat(seq)).await?;
                awaiting_ack = true;
            }
            frame = read.next() => {
                let Some(frame) = frame else {
                    return Ok(Outcome::Resume);
                };
                let bytes = match frame? {
                    WsMessage::Binary(buf) => match inflater.extend(&buf)? {
                        Some(decoded) => decoded,
                        None => continue,
                    },
                    WsMessage::Text(text) => text.as_bytes().to_vec(),
                    WsMessage::Close(frame) => {
                        return close_outcome(frame);
                    }
                    WsMessage::Ping(_) | WsMessage::Pong(_) | WsMessage::Frame(_) => continue,
                };

                let payload: Payload = serde_json::from_slice(&bytes)?;

                // Track sequence on the live session.
                if let (Some(s), Some(sess)) = (payload.s, session.as_mut()) {
                    sess.seq = s;
                }

                match payload.op {
                    opcode::HELLO => {
                        let interval_ms = payload
                            .d
                            .get("heartbeat_interval")
                            .and_then(Value::as_u64)
                            .unwrap_or(41_250);
                        heartbeat = jittered_interval(interval_ms);
                        heartbeat.set_missed_tick_behavior(MissedTickBehavior::Delay);
                        hb_started = true;
                        awaiting_ack = false;

                        if resuming {
                            if let Some(sess) = session.as_ref() {
                                send(&mut write, &identify::resume(token, &sess.id, sess.seq)).await?;
                            }
                        } else {
                            send(&mut write, &identify::identify(token)).await?;
                        }
                    }
                    opcode::HEARTBEAT => {
                        // Server asked for an immediate heartbeat.
                        let seq = session.as_ref().map(|s| s.seq);
                        send(&mut write, &identify::heartbeat(seq)).await?;
                    }
                    opcode::HEARTBEAT_ACK => {
                        awaiting_ack = false;
                    }
                    opcode::RECONNECT => {
                        return Ok(Outcome::Resume);
                    }
                    opcode::INVALID_SESSION => {
                        let resumable = payload.d.as_bool().unwrap_or(false);
                        return Ok(if resumable {
                            Outcome::Resume
                        } else {
                            Outcome::Reidentify
                        });
                    }
                    opcode::DISPATCH => {
                        dispatch(&payload, session, tx).await;
                    }
                    other => tracing::debug!(op = other, "unhandled opcode"),
                }
            }
        }
    }
}

/// Route a DISPATCH (op 0) to a typed [`Event`].
async fn dispatch(payload: &Payload, session: &mut Option<Session>, tx: &mpsc::Sender<Event>) {
    let kind = payload.t.clone().unwrap_or_default();
    match kind.as_str() {
        "READY" => {
            let id = payload
                .d
                .get("session_id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let resume_base = payload
                .d
                .get("resume_gateway_url")
                .and_then(Value::as_str)
                .unwrap_or("wss://gateway.discord.gg");
            let resume_url = format!(
                "{}/?v=10&encoding=json&compress=zlib-stream",
                resume_base.trim_end_matches('/')
            );
            *session = Some(Session {
                id: id.clone(),
                seq: payload.s.unwrap_or(0),
                resume_url,
            });
            let user = payload.d.get("user").cloned().unwrap_or(Value::Null);
            let _ = tx
                .send(Event::Ready {
                    session_id: id,
                    user,
                })
                .await;
        }
        "RESUMED" => {
            let _ = tx.send(Event::Resumed).await;
        }
        "MESSAGE_CREATE" => match serde_json::from_value::<Message>(payload.d.clone()) {
            Ok(message) => {
                let _ = tx.send(Event::MessageCreate(Box::new(message))).await;
            }
            Err(err) => tracing::debug!(%err, "could not parse MESSAGE_CREATE"),
        },
        _ => {
            let _ = tx
                .send(Event::Dispatch {
                    kind,
                    data: payload.d.clone(),
                })
                .await;
        }
    }
}

/// Map a gateway close frame to a reconnection decision.
fn close_outcome(
    frame: Option<tokio_tungstenite::tungstenite::protocol::CloseFrame>,
) -> Result<Outcome, ProtocolError> {
    let (code, reason) = match frame {
        Some(f) => (u16::from(f.code), f.reason.to_string()),
        None => return Ok(Outcome::Resume),
    };
    match code {
        // Authentication failed — the token is bad/revoked. Fatal.
        4004 => Err(ProtocolError::FatalClose { code, reason }),
        // Non-resumable session errors: start over with a fresh IDENTIFY.
        4007 | 4009 | 4010 | 4011 | 4012 | 4013 | 4014 => Ok(Outcome::Reidentify),
        // Everything else (incl. transient/network closes) is resumable.
        _ => Ok(Outcome::Resume),
    }
}

/// Heartbeat interval with the spec-mandated initial jitter (first beat at a
/// random fraction of the interval to avoid thundering-herd).
fn jittered_interval(interval_ms: u64) -> tokio::time::Interval {
    let fraction = pseudo_random_fraction();
    let jitter = Duration::from_millis((interval_ms as f64 * fraction) as u64);
    interval_at(Instant::now() + jitter, Duration::from_millis(interval_ms))
}

/// Cheap [0,1) value from the system clock — enough for heartbeat jitter; not
/// worth pulling in the `rand` crate.
fn pseudo_random_fraction() -> f64 {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    (nanos % 1_000) as f64 / 1_000.0
}

async fn send<S>(write: &mut S, value: &Value) -> Result<(), ProtocolError>
where
    S: SinkExt<WsMessage, Error = tokio_tungstenite::tungstenite::Error> + Unpin,
{
    let text = serde_json::to_string(value)?;
    write.send(WsMessage::text(text)).await?;
    Ok(())
}

use thiserror::Error;

/// Errors surfaced by the REST and Gateway layers.
#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("websocket error: {0}")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("invalid auth header")]
    Header(#[from] reqwest::header::InvalidHeaderValue),

    #[error("zlib-stream decompress error: {0}")]
    Decompress(#[from] flate2::DecompressError),

    /// Discord closed the gateway with a non-resumable, fatal code
    /// (e.g. 4004 authentication failed — the token is bad/revoked).
    #[error("fatal gateway close {code}: {reason}")]
    FatalClose { code: u16, reason: String },

    #[error("{0}")]
    Other(String),
}

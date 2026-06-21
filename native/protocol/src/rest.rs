//! Thin REST client. Authenticated with a raw **user token**.

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::{json, Value};

use crate::error::ProtocolError;

/// Discord REST API base (v10).
pub const API_BASE: &str = "https://discord.com/api/v10";

/// A modern Firefox UA. Discord fingerprints clients; the gateway IDENTIFY
/// `properties` should stay consistent with this string.
pub const USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64; rv:128.0) Gecko/20100101 Firefox/128.0";

#[derive(Clone)]
pub struct RestClient {
    http: reqwest::Client,
}

impl RestClient {
    pub fn new(token: impl AsRef<str>) -> Result<Self, ProtocolError> {
        let mut headers = HeaderMap::new();
        // User token: sent raw. (A *bot* token would be prefixed with "Bot ".)
        let mut auth = HeaderValue::from_str(token.as_ref())?;
        auth.set_sensitive(true);
        headers.insert(AUTHORIZATION, auth);

        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .default_headers(headers)
            .build()?;
        Ok(Self { http })
    }

    /// `GET /users/@me` — proves the token authenticates.
    pub async fn current_user(&self) -> Result<Value, ProtocolError> {
        self.get("/users/@me").await
    }

    /// `GET /users/@me/guilds` — the guild list the account can see.
    pub async fn my_guilds(&self) -> Result<Value, ProtocolError> {
        self.get("/users/@me/guilds").await
    }

    /// `POST /channels/{id}/messages` — send a plain-text message.
    pub async fn create_message(
        &self,
        channel_id: &str,
        content: &str,
    ) -> Result<Value, ProtocolError> {
        let resp = self
            .http
            .post(format!("{API_BASE}/channels/{channel_id}/messages"))
            .json(&json!({ "content": content }))
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }

    async fn get(&self, path: &str) -> Result<Value, ProtocolError> {
        let resp = self
            .http
            .get(format!("{API_BASE}{path}"))
            .send()
            .await?
            .error_for_status()?;
        Ok(resp.json().await?)
    }
}

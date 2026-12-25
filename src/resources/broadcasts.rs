use reqwest::Method;
use serde::Serialize;
use serde_json::{json, Value};

use crate::client::{id, Postilon};
use crate::Result;

/// Marketing email to a segment of contacts (<https://postilon.com/docs/broadcasts>).
#[derive(Debug, Clone, Copy)]
pub struct Broadcasts<'a> {
    pub(crate) client: &'a Postilon,
}

impl Broadcasts<'_> {
    /// Creates a draft: `name`, `from`, `reply_to`, `subject`, `preview_text`, `segment_id`,
    /// `topic_id`, `html` and `text`. With `send` set to `true` it is sent, or scheduled at
    /// `scheduled_at`, too.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/broadcasts", params).await
    }

    /// Newest first, without content.
    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/broadcasts", params).await
    }

    /// With `stats` once sent.
    pub async fn get(&self, broadcast_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/broadcasts/{}", id(broadcast_id)?), ()).await
    }

    /// Changes a draft or scheduled broadcast.
    pub async fn update(&self, broadcast_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/broadcasts/{}", id(broadcast_id)?), params).await
    }

    /// Deletes a draft, scheduled or canceled broadcast.
    pub async fn delete(&self, broadcast_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/broadcasts/{}", id(broadcast_id)?), ()).await
    }

    /// Sends now, or with `scheduled_at` (RFC 3339, up to 30 days ahead) at that time.
    pub async fn send(&self, broadcast_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/broadcasts/{}/send", id(broadcast_id)?), params).await
    }

    /// Stops a scheduled broadcast, or the queued emails of a sent one.
    pub async fn cancel(&self, broadcast_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/broadcasts/{}/cancel", id(broadcast_id)?), ()).await
    }

    /// Ends an A/B test early: the version, "a", "b", "c" or "d", goes to the rest of the segment now.
    pub async fn choose_winner(&self, broadcast_id: &str, winner: &str) -> Result<Value> {
        self.client
            .call(Method::POST, &format!("/v1/broadcasts/{}/winner", id(broadcast_id)?), json!({ "winner": winner }))
            .await
    }

    /// Copies the broadcast into a new draft.
    pub async fn duplicate(&self, broadcast_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/broadcasts/{}/duplicate", id(broadcast_id)?), ()).await
    }

    /// Sends a test to up to 5 addresses: `{ "to": ["you@acme.com"] }`.
    pub async fn test(&self, broadcast_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/broadcasts/{}/test", id(broadcast_id)?), params).await
    }

    /// The broadcast's emails and their status.
    /// Takes `status`, `limit` and `offset`.
    pub async fn list_recipients(&self, broadcast_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/broadcasts/{}/recipients", id(broadcast_id)?), params).await
    }

    /// `GET /v1/broadcasts/{id}/recipients/export.csv`: every email of the broadcast as CSV text, with when it
    /// was delivered, first opened and first clicked.
    pub async fn export_recipients_csv(&self, broadcast_id: &str) -> Result<String> {
        self.client.text(&format!("/v1/broadcasts/{}/recipients/export.csv", id(broadcast_id)?), ()).await
    }
}

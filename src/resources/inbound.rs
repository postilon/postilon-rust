use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Email received on an inbound domain (<https://postilon.com/docs/inbound>).
#[derive(Debug, Clone, Copy)]
pub struct Inbound<'a> {
    pub(crate) client: &'a Postilon,
}

impl Inbound<'_> {
    /// `GET /v1/inbound`, newest first; `q` searches the subject, sender and recipient.
    /// Takes `q`, `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/inbound", params).await
    }

    /// `GET /v1/inbound/{id}`, with its headers.
    pub async fn get(&self, inbound_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/inbound/{}", id(inbound_id)?), ()).await
    }

    /// Attachment `index` (from 0, as in `attachments`), as a binary string.
    pub async fn attachment(&self, inbound_id: &str, index: u32) -> Result<Vec<u8>> {
        self.client.bytes(&format!("/v1/inbound/{}/attachments/{}", id(inbound_id)?, index), ()).await
    }

    /// The message as received (RFC 5322).
    pub async fn raw(&self, inbound_id: &str) -> Result<Vec<u8>> {
        self.client.bytes(&format!("/v1/inbound/{}/raw", id(inbound_id)?), ()).await
    }

    /// `POST /v1/inbound/{id}/forward`: sends the email on, with its attachments, to `to` (an address
    /// or a list); answers go to its sender. `from` is an address on a verified domain; by default
    /// the address that received the email, under its sender's name. Needs a live key.
    pub async fn forward(&self, inbound_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/inbound/{}/forward", id(inbound_id)?), params).await
    }

    /// Like [`forward`](Self::forward), with an idempotency key.
    pub async fn forward_with_key(
        &self,
        inbound_id: &str,
        params: impl Serialize,
        idempotency_key: &str,
    ) -> Result<Value> {
        self.client
            .call_with_key(Method::POST, &format!("/v1/inbound/{}/forward", id(inbound_id)?), params, idempotency_key)
            .await
    }
}

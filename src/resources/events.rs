use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Custom events that start automations (<https://postilon.com/docs/automations>). An event is named by its ID or name.
#[derive(Debug, Clone, Copy)]
pub struct Events<'a> {
    pub(crate) client: &'a Postilon,
}

impl Events<'_> {
    /// `POST /v1/events/send`: `event`, `email` or `contact_id`, and `payload`; every active
    /// automation triggered by the event starts a run.
    pub async fn send(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/events/send", params).await
    }

    /// Like [`send`](Self::send), with an `Idempotency-Key` header: for 24 hours, the same key for the same
    /// event and contact starts nothing more.
    pub async fn send_with_key(&self, params: impl Serialize, idempotency_key: &str) -> Result<Value> {
        self.client.call_with_key(Method::POST, "/v1/events/send", params, idempotency_key).await
    }

    /// Adds an event: `name`, with an optional `schema`.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/events", params).await
    }

    /// Every event, with `received_30d` and `last_received_at`, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/events", ()).await
    }

    pub async fn get(&self, event: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/events/{}", id(event)?), ()).await
    }

    /// Replaces the event's `schema`.
    pub async fn update(&self, event: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/events/{}", id(event)?), params).await
    }

    pub async fn delete(&self, event: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/events/{}", id(event)?), ()).await
    }
}

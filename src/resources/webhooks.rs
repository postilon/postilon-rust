use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Endpoints that receive the workspace's events.
#[derive(Debug, Clone, Copy)]
pub struct Webhooks<'a> {
    pub(crate) client: &'a Postilon,
}

impl Webhooks<'_> {
    /// The response's `signing_secret` is the key for `verify_signature`.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/webhooks", params).await
    }

    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/webhooks", params).await
    }

    pub async fn get(&self, webhook_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/webhooks/{}", id(webhook_id)?), ()).await
    }

    pub async fn update(&self, webhook_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/webhooks/{}", id(webhook_id)?), params).await
    }

    pub async fn delete(&self, webhook_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/webhooks/{}", id(webhook_id)?), ()).await
    }

    /// Sends a `webhook.test` event to the endpoint.
    pub async fn test(&self, webhook_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/webhooks/{}/test", id(webhook_id)?), ()).await
    }

    /// `GET /v1/webhooks/events`: the event types an endpoint can subscribe to.
    pub async fn list_event_types(&self) -> Result<Value> {
        self.client.fetch("/v1/webhooks/events", ()).await
    }

    /// Recent deliveries, optionally of one endpoint (`webhook_id`) or with one `status`.
    /// Takes `webhook_id`, `status` (`pending`, `delivered` or `failed`), `limit` and `offset`.
    pub async fn list_deliveries(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/webhooks/deliveries", params).await
    }

    /// Queues the endpoint's failed deliveries again, the oldest first and at most 10,000 in one call;
    /// `queued` in the answer says how many. Test events stay failed.
    pub async fn replay_failed(&self, webhook_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/webhooks/{}/replay-failed", id(webhook_id)?), ()).await
    }

    /// Gives the endpoint a new `signing_secret`. The old one signs too for `keep_old_hours` (0 to 24, 24
    /// by default), so you can put the new one in place without refusing a request.
    pub async fn rotate_secret(&self, webhook_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/webhooks/{}/rotate-secret", id(webhook_id)?), params).await
    }

    /// Sends a delivery again, as a new delivery.
    pub async fn replay_delivery(&self, delivery_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/webhooks/deliveries/{}/replay", id(delivery_id)?), ()).await
    }
}

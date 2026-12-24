use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// API keys of the workspace. A key cannot create one that may do more than itself.
#[derive(Debug, Clone, Copy)]
pub struct ApiKeys<'a> {
    pub(crate) client: &'a Postilon,
}

impl ApiKeys<'_> {
    /// `POST /v1/api-keys`: `name`, and optionally `scope` (`full_access`, `sending_access`, or
    /// `custom` with `permissions` such as `{ "emails": "write", "domains": "read" }`), `environment`
    /// (`live` or `test`), `expires_in_days`, `domain_id` and `stream`. Returns `api_key` and
    /// `token`, the key itself, shown only this once.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/api-keys", params).await
    }

    /// Keys without their secret.
    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/api-keys", params).await
    }

    /// Stops the key until it is resumed.
    pub async fn pause(&self, api_key_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/api-keys/{}/pause", id(api_key_id)?), ()).await
    }

    /// Lets a paused key work again. A restricted key cannot resume one that may do more.
    pub async fn resume(&self, api_key_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/api-keys/{}/resume", id(api_key_id)?), ()).await
    }

    /// Stops the key at once, for good; it stays listed as `revoked`.
    pub async fn revoke(&self, api_key_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/api-keys/{}/revoke", id(api_key_id)?), ()).await
    }

    pub async fn delete(&self, api_key_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/api-keys/{}", id(api_key_id)?), ()).await
    }
}

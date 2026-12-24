use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Addresses the workspace no longer sends to.
#[derive(Debug, Clone, Copy)]
pub struct Suppressions<'a> {
    pub(crate) client: &'a Postilon,
}

impl Suppressions<'_> {
    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/suppressions", params).await
    }

    /// `email_address`, with optional `reason` (default `manual`) and `stream` (left out: every stream).
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/suppressions", params).await
    }

    /// Removes a suppression (`sup_…`), so the address can be sent to again.
    pub async fn delete(&self, suppression_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/suppressions/{}", id(suppression_id)?), ()).await
    }
}

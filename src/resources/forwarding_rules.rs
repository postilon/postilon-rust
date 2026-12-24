use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Rules that forward received email (<https://postilon.com/docs/inbound#forwarding>). Changing them
/// needs a live key.
#[derive(Debug, Clone, Copy)]
pub struct ForwardingRules<'a> {
    pub(crate) client: &'a Postilon,
}

impl ForwardingRules<'_> {
    /// `recipient` (an address on an inbound domain, or `*@reply.acme.com` for every address there),
    /// `forward_to` (an address or up to 5), `from_contains` and `subject_contains` (only emails whose
    /// sender or subject contains the text) and `enabled` (default `true`).
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/forwarding-rules", params).await
    }

    /// Every rule, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/forwarding-rules", ()).await
    }

    pub async fn get(&self, rule_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/forwarding-rules/{}", id(rule_id)?), ()).await
    }

    /// Changes `from_contains`, `subject_contains`, `forward_to` or `enabled`.
    pub async fn update(&self, rule_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/forwarding-rules/{}", id(rule_id)?), params).await
    }

    pub async fn delete(&self, rule_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/forwarding-rules/{}", id(rule_id)?), ()).await
    }
}

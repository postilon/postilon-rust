use reqwest::Method;
use serde::Serialize;
use serde_json::{json, Value};

use crate::client::{id, to_value, Postilon};
use crate::Result;

/// Groups of contacts that broadcasts go to (<https://postilon.com/docs/audience#segments>).
#[derive(Debug, Clone, Copy)]
pub struct Segments<'a> {
    pub(crate) client: &'a Postilon,
}

impl Segments<'_> {
    /// `name`, and `conditions` for a dynamic segment, which holds the contacts that meet them:
    /// `{ "type": "rule", "field": "contact.properties.plan", "operator": "eq", "value": "pro" }`.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/segments", params).await
    }

    /// Every segment, with its `contact_count`, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/segments", ()).await
    }

    pub async fn get(&self, segment_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/segments/{}", id(segment_id)?), ()).await
    }

    /// How many contacts meet `conditions` now (`contact_count`), without creating a segment.
    pub async fn preview(&self, conditions: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/segments/preview", json!({ "conditions": to_value(conditions)? })).await
    }

    /// Renames the segment, or replaces a dynamic segment's `conditions`.
    pub async fn update(&self, segment_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/segments/{}", id(segment_id)?), params).await
    }

    /// Deletes the segment; its contacts stay.
    pub async fn delete(&self, segment_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/segments/{}", id(segment_id)?), ()).await
    }

    /// The segment's contacts, newest first.
    /// Takes `q`, `limit` and `offset`.
    pub async fn list_contacts(&self, segment_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/segments/{}/contacts", id(segment_id)?), params).await
    }
}

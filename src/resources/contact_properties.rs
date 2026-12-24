use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// The workspace's own contact fields (<https://postilon.com/docs/audience#properties>).
#[derive(Debug, Clone, Copy)]
pub struct ContactProperties<'a> {
    pub(crate) client: &'a Postilon,
}

impl ContactProperties<'_> {
    /// `key` (letters, digits and underscores), `type` (`string`, `number` or `boolean`) and an
    /// optional `fallback_value`.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/contact-properties", params).await
    }

    /// Every property, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/contact-properties", ()).await
    }

    pub async fn get(&self, property_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/contact-properties/{}", id(property_id)?), ()).await
    }

    /// Changes the `fallback_value`.
    pub async fn update(&self, property_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/contact-properties/{}", id(property_id)?), params).await
    }

    /// Deletes the property and every contact's value for it.
    pub async fn delete(&self, property_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/contact-properties/{}", id(property_id)?), ()).await
    }
}

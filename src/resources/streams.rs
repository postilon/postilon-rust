use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Sending streams keep kinds of email apart, such as receipts and password resets, each with its
/// own suppressions. `transactional` is the default stream and cannot be changed or deleted.
#[derive(Debug, Clone, Copy)]
pub struct Streams<'a> {
    pub(crate) client: &'a Postilon,
}

impl Streams<'_> {
    /// Every stream, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/streams", ()).await
    }

    /// `name` is 1 to 32 lowercase letters, digits or hyphens; `description` is optional.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/streams", params).await
    }

    pub async fn get(&self, name: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/streams/{}", id(name)?), ()).await
    }

    /// Changes the `description`.
    pub async fn update(&self, name: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/streams/{}", id(name)?), params).await
    }

    /// Fails with `409 stream_in_use` while an active API key sends in the stream.
    pub async fn delete(&self, name: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/streams/{}", id(name)?), ()).await
    }
}

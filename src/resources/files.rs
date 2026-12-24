use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Files kept for attaching to many emails.
#[derive(Debug, Clone, Copy)]
pub struct Files<'a> {
    pub(crate) client: &'a Postilon,
}

impl Files<'_> {
    /// Uploads an attachment to reuse in many emails by its ID, as `file_id`. Takes
    /// `filename`, `content_type` and `content`, the file in Base64.
    pub async fn upload(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/files", params).await
    }

    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/files", params).await
    }

    pub async fn delete(&self, file_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/files/{}", id(file_id)?), ()).await
    }
}

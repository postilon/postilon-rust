use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// The kinds of email contacts subscribe to or leave (<https://postilon.com/docs/audience#topics>).
#[derive(Debug, Clone, Copy)]
pub struct Topics<'a> {
    pub(crate) client: &'a Postilon,
}

impl Topics<'_> {
    /// `name`, `description`, `default_subscription` (`opt_in` or `opt_out`, cannot change later)
    /// and `visibility` (`public` or `private`).
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/topics", params).await
    }

    /// Every topic, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/topics", ()).await
    }

    pub async fn get(&self, topic_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/topics/{}", id(topic_id)?), ()).await
    }

    pub async fn update(&self, topic_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/topics/{}", id(topic_id)?), params).await
    }

    pub async fn delete(&self, topic_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/topics/{}", id(topic_id)?), ()).await
    }
}

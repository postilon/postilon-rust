use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Signup forms that add people to the Audience (<https://postilon.com/docs/forms>).
#[derive(Debug, Clone, Copy)]
pub struct Forms<'a> {
    pub(crate) client: &'a Postilon,
}

impl Forms<'_> {
    /// `name`, and for example `title`, `fields` (each with `key`, `label` and `required`),
    /// `segment_ids`, `topic_ids`, and `confirmation` with the `from` of the double opt-in email,
    /// which is on unless `double_opt_in` is `false`.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/forms", params).await
    }

    /// Every form, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/forms", ()).await
    }

    pub async fn get(&self, form_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/forms/{}", id(form_id)?), ()).await
    }

    pub async fn update(&self, form_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/forms/{}", id(form_id)?), params).await
    }

    /// Deletes the form and its signups; the contacts stay.
    pub async fn delete(&self, form_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/forms/{}", id(form_id)?), ()).await
    }

    /// Who signed up, newest first: one entry per email address.
    /// Takes `status` (`pending` or `confirmed`), `limit` and `offset`.
    pub async fn list_submissions(&self, form_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/forms/{}/submissions", id(form_id)?), params).await
    }
}

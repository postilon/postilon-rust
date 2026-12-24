use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Templates with a draft and published versions.
#[derive(Debug, Clone, Copy)]
pub struct Templates<'a> {
    pub(crate) client: &'a Postilon,
}

impl Templates<'_> {
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/templates", params).await
    }

    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/templates", params).await
    }

    pub async fn get(&self, template_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/templates/{}", id(template_id)?), ()).await
    }

    /// Changes the draft; emails keep using the published version until `publish`. Fields left out
    /// (or empty) keep their current value; `variables` replaces the list (`[]` clears it).
    pub async fn update(&self, template_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/templates/{}", id(template_id)?), params).await
    }

    /// Publishes the draft: emails sent from then on use it.
    pub async fn publish(&self, template_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/templates/{}/publish", id(template_id)?), ()).await
    }

    /// Copies the draft into a new draft template named `<name> (copy)`.
    pub async fn duplicate(&self, template_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/templates/{}/duplicate", id(template_id)?), ()).await
    }

    /// The versions the template was published in, newest first, without their content; the newest 50
    /// are kept.
    /// Takes `limit` and `offset`.
    pub async fn list_versions(&self, template_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/templates/{}/versions", id(template_id)?), params).await
    }

    pub async fn get_version(&self, template_id: &str, version: u32) -> Result<Value> {
        self.client.fetch(&format!("/v1/templates/{}/versions/{}", id(template_id)?, version), ()).await
    }

    /// Copies a version into the draft, replacing it; emails use it once the draft is published.
    pub async fn restore_version(&self, template_id: &str, version: u32) -> Result<Value> {
        self.client
            .call(Method::POST, &format!("/v1/templates/{}/versions/{}/restore", id(template_id)?, version), ())
            .await
    }

    /// Lets one of your customers edit the template inside your product: put the session's `url` in an
    /// iframe. Takes `origins` (the sites that may show it), `customer`, `can_publish` and
    /// `expires_in` (seconds). Call it from your server, for the person who is signed in there. Needs a
    /// Scale plan.
    pub async fn create_editor_session(&self, template_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/templates/{}/editor-sessions", id(template_id)?), params).await
    }

    /// Ends an editor session at once.
    pub async fn delete_editor_session(&self, template_id: &str, session_id: &str) -> Result<Value> {
        self.client
            .call(
                Method::DELETE,
                &format!("/v1/templates/{}/editor-sessions/{}", id(template_id)?, id(session_id)?),
                (),
            )
            .await
    }

    pub async fn delete(&self, template_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/templates/{}", id(template_id)?), ()).await
    }
}

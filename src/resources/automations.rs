use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Emails sent on their own when an event, segment or property change starts a run (<https://postilon.com/docs/automations>).
#[derive(Debug, Clone, Copy)]
pub struct Automations<'a> {
    pub(crate) client: &'a Postilon,
}

impl Automations<'_> {
    /// Creates a draft: `name`, `trigger` and `steps`; with `status` `active`, it is activated too.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/automations", params).await
    }

    /// Newest first, without step content.
    /// Takes `status`, `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/automations", params).await
    }

    /// With `stats` of its runs and emails.
    pub async fn get(&self, automation_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/automations/{}", id(automation_id)?), ()).await
    }

    /// Changes a draft or paused automation; of an active one, only `name`.
    pub async fn update(&self, automation_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/automations/{}", id(automation_id)?), params).await
    }

    /// Deletes the automation and its runs.
    pub async fn delete(&self, automation_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/automations/{}", id(automation_id)?), ()).await
    }

    /// Copies the automation, without its runs, into a new draft named `<name> (copy)`.
    pub async fn duplicate(&self, automation_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/automations/{}/duplicate", id(automation_id)?), ()).await
    }

    /// Checks the automation and turns it on.
    pub async fn activate(&self, automation_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/automations/{}/activate", id(automation_id)?), ()).await
    }

    /// Stops new runs; runs in progress wait.
    pub async fn pause(&self, automation_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/automations/{}/pause", id(automation_id)?), ()).await
    }

    /// Sends a `send_email` step, in any branch, as a test to up to 5 addresses:
    /// `{ "to": ["you@acme.com"], "payload": { "plan": "free" } }`, `payload` filling `{{ event.* }}`.
    pub async fn test_step(&self, automation_id: &str, step_key: &str, params: impl Serialize) -> Result<Value> {
        self.client
            .call(Method::POST, &format!("/v1/automations/{}/steps/{}/test", id(automation_id)?, id(step_key)?), params)
            .await
    }

    /// The automation's runs, newest first.
    /// Takes `status` (comma-separated, such as `running,failed`), `limit` and `offset`.
    pub async fn list_runs(&self, automation_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/automations/{}/runs", id(automation_id)?), params).await
    }

    /// One run, with the steps it went through.
    pub async fn get_run(&self, automation_id: &str, run_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/automations/{}/runs/{}", id(automation_id)?, id(run_id)?), ()).await
    }

    /// Cancels a running or `quota_exceeded` run.
    pub async fn cancel_run(&self, automation_id: &str, run_id: &str) -> Result<Value> {
        self.client
            .call(Method::POST, &format!("/v1/automations/{}/runs/{}/cancel", id(automation_id)?, id(run_id)?), ())
            .await
    }

    /// Retries a run without sending the event again; the automation must be active. A `failed` run is
    /// retried once, within 30 days, if it sent no email, as a new run from the trigger (`retry_of`); a
    /// `quota_exceeded` run goes on at once (402 `card_required`, or 429 `marketing_limit_reached` while
    /// what held it is there). Returns the run that goes on. It can send real email.
    pub async fn retry_run(&self, automation_id: &str, run_id: &str) -> Result<Value> {
        self.client
            .call(Method::POST, &format!("/v1/automations/{}/runs/{}/retry", id(automation_id)?, id(run_id)?), ())
            .await
    }
}

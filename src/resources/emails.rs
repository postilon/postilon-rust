use reqwest::Method;
use serde::Serialize;
use serde_json::{json, Value};

use crate::client::{id, Postilon};
use crate::Result;

/// Sending email, and the emails sent.
#[derive(Debug, Clone, Copy)]
pub struct Emails<'a> {
    pub(crate) client: &'a Postilon,
}

impl Emails<'_> {
    /// `POST /v1/emails`. Without `stream`, the email goes in the API key's stream, else `transactional`.
    pub async fn send(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/emails", params).await
    }

    /// Like [`send`](Self::send), with an `Idempotency-Key` header: a retry with the same key and body
    /// returns the original response instead of sending again.
    pub async fn send_with_key(&self, params: impl Serialize, idempotency_key: &str) -> Result<Value> {
        self.client.call_with_key(Method::POST, "/v1/emails", params, idempotency_key).await
    }

    /// `POST /v1/emails/batch`: up to 1,000 emails. Either a list of whole emails, each with its own `from`,
    /// `to`, content and `scheduled_at` (as Resend's batch send, without `attachments`), or shared content
    /// with a `batch` of recipients. One email that cannot be sent refuses the whole batch.
    pub async fn send_batch(&self, params: impl Serialize) -> Result<Value> {
        self.send_batch_with(params, None, None).await
    }

    /// Like [`send_batch`](Self::send_batch), with an idempotency key for the whole batch and a
    /// `batch_validation`: with `"permissive"`, an email that cannot be sent is left out and listed in the
    /// answer's `errors`, and the others are sent.
    pub async fn send_batch_with(
        &self,
        params: impl Serialize,
        idempotency_key: Option<&str>,
        batch_validation: Option<&str>,
    ) -> Result<Value> {
        self.client.batch(params, idempotency_key, batch_validation).await
    }

    /// `GET /v1/emails/{id}`, with its events.
    pub async fn get(&self, email_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/emails/{}", id(email_id)?), ()).await
    }

    /// `GET /v1/emails`, newest first. Takes `limit`, `offset`, `status`, `q` (searches the subject,
    /// ID, sender and recipients), `source` (`api` or `smtp`), `stream`, `api_key_id` (emails sent
    /// with this API key), `days`, or `from` and `to` (`YYYY-MM-DD`, in the time zone `tz`), `tag`
    /// (`name:value`, or a name) and `template_id`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/emails", params).await
    }

    /// `GET /v1/emails/events`: the events of all emails, oldest first, for copying them into a
    /// warehouse. Takes `after` (the last answer's `next_cursor`), `type` (such as
    /// `email.delivered,email.bounced`), `since` (RFC 3339) and `limit` (100, at most 1,000). An event
    /// is listed about a minute after it was recorded.
    pub async fn list_events(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/emails/events", params).await
    }

    /// `PATCH /v1/emails/{id}`: moves a scheduled email to a new `scheduled_at` in the future
    /// (`400 invalid_scheduled_at` otherwise), and adds an `email.rescheduled` event. Fails with
    /// `409 cannot_reschedule` once it is no longer `scheduled`.
    pub async fn update(&self, email_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/emails/{}", id(email_id)?), params).await
    }

    /// `POST /v1/emails/{id}/cancel`: a queued or scheduled email; fails with `409 cannot_cancel`
    /// once delivery started.
    pub async fn cancel(&self, email_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/emails/{}/cancel", id(email_id)?), ()).await
    }

    /// `POST /v1/emails/{id}/resend`: sends an email again, as a new email with the same content, to the
    /// same people (`()`) or to those in `to`. For email sent through the API or SMTP whose content is still
    /// stored; fails with `409 cannot_resend` while it waits to be sent.
    pub async fn resend(&self, email_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/emails/{}/resend", id(email_id)?), params).await
    }

    /// Like [`resend`](Self::resend), with an `Idempotency-Key` header, so that a retry never sends twice.
    pub async fn resend_with_key(
        &self,
        email_id: &str,
        params: impl Serialize,
        idempotency_key: &str,
    ) -> Result<Value> {
        let path = format!("/v1/emails/{}/resend", id(email_id)?);
        self.client.call_with_key(Method::POST, &path, params, idempotency_key).await
    }

    /// `POST /v1/emails/check`: looks for problems in an email without sending it, and opens its links.
    /// Takes `from`, `subject`, `html` and `text`. At most 20 a minute.
    pub async fn check(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/emails/check", params).await
    }

    /// `POST /v1/emails/validate`: whether mail to an address is likely to arrive, without sending any:
    /// `result` is `deliverable`, `risky` or `undeliverable`, with a `reason`. 40 credits per address,
    /// for workspaces with a paid plan; at most 10 a second.
    pub async fn validate(&self, email: &str) -> Result<Value> {
        self.client.call(Method::POST, "/v1/emails/validate", json!({ "email": email })).await
    }

    /// `POST /v1/emails/validate/batch`: `validate` for 1 to 100 addresses at once, about 10 a second:
    /// `data` in the order of the request, and `credits_used`. Credits for all are needed at the start;
    /// an address listed twice costs once, and one without an answer (`unknown`) nothing.
    pub async fn validate_batch(&self, emails: &[&str]) -> Result<Value> {
        self.client.call(Method::POST, "/v1/emails/validate/batch", json!({ "emails": emails })).await
    }

    /// `POST /v1/emails/{id}/share`: a link (`url`) that shows the email to anyone who has it, until
    /// `expires_at`, 48 hours later. It cannot be taken back, so do not share an email with a password
    /// reset link or a code in it.
    pub async fn share(&self, email_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/emails/{}/share", id(email_id)?), ()).await
    }

    /// `GET /v1/emails/export.csv`: the workspace's emails as CSV text, newest first; all of them, or
    /// those the filters of `list` match (without `limit` and `offset`).
    pub async fn export_csv(&self, params: impl Serialize) -> Result<String> {
        self.client.text("/v1/emails/export.csv", params).await
    }
}

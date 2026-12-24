use reqwest::Method;
use serde::Serialize;
use serde_json::{json, Value};

use crate::client::{id, Postilon};
use crate::Result;

/// Mailboxes on an inbound domain, with threads to read, label and answer
/// (<https://postilon.com/docs/inboxes>). `inbox_id` is the inbox's ID (`ibx_…`) or its address.
#[derive(Debug, Clone, Copy)]
pub struct Inboxes<'a> {
    pub(crate) client: &'a Postilon,
}

impl Inboxes<'_> {
    /// `email_address` (on an inbound domain), with optional `name` and `from_name`.
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/inboxes", params).await
    }

    /// Every inbox, newest first, in one list.
    pub async fn list(&self) -> Result<Value> {
        self.client.fetch("/v1/inboxes", ()).await
    }

    pub async fn get(&self, inbox_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/inboxes/{}", id(inbox_id)?), ()).await
    }

    /// Changes `name` or `from_name` (`""` removes it).
    pub async fn update(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/inboxes/{}", id(inbox_id)?), params).await
    }

    /// Deletes the inbox with its threads and labels.
    pub async fn delete(&self, inbox_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/inboxes/{}", id(inbox_id)?), ()).await
    }

    /// `POST /v1/inboxes/{inbox_id}/emails`: sends a new email from the inbox, starting a thread:
    /// `to`, `cc`, `bcc`, `subject`, `html` or `text`, `attachments`. Needs a live key.
    pub async fn send(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/inboxes/{}/emails", id(inbox_id)?), params).await
    }

    /// Like [`send`](Self::send), with an idempotency key.
    pub async fn send_with_key(&self, inbox_id: &str, params: impl Serialize, idempotency_key: &str) -> Result<Value> {
        self.client
            .call_with_key(Method::POST, &format!("/v1/inboxes/{}/emails", id(inbox_id)?), params, idempotency_key)
            .await
    }

    /// Threads, most recently active first. Takes `folders` (comma-separated, default `inbox`),
    /// `labels` (comma-separated label IDs), `read` (`true` or `false`), `assignee` (a member's email
    /// address, or `none`), `q`, `limit` and `offset`.
    pub async fn list_threads(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/inboxes/{}/threads", id(inbox_id)?), params).await
    }

    /// Like `list_threads`, with the search in `query`: it matches the subject, the addresses and the
    /// text of the messages.
    pub async fn search_threads(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/inboxes/{}/threads/search", id(inbox_id)?), params).await
    }

    pub async fn get_thread(&self, inbox_id: &str, thread_id: &str) -> Result<Value> {
        self.client.fetch(&thread_path(inbox_id, thread_id)?, ()).await
    }

    /// Marks it read or unread with `read`, moves it with `folder` (`inbox`, `archive`, `spam` or
    /// `trash`), or assigns it with `assignee_email` (an active member's; `null` for nobody).
    pub async fn update_thread(&self, inbox_id: &str, thread_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &thread_path(inbox_id, thread_id)?, params).await
    }

    /// Moves the thread to the trash.
    pub async fn delete_thread(&self, inbox_id: &str, thread_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &thread_path(inbox_id, thread_id)?, ()).await
    }

    /// The thread's messages, oldest first, with their content.
    pub async fn list_thread_emails(&self, inbox_id: &str, thread_id: &str) -> Result<Value> {
        self.client.fetch(&format!("{}/emails", thread_path(inbox_id, thread_id)?), ()).await
    }

    pub async fn get_thread_email(&self, inbox_id: &str, thread_id: &str, email_id: &str) -> Result<Value> {
        self.client.fetch(&format!("{}/emails/{}", thread_path(inbox_id, thread_id)?, id(email_id)?), ()).await
    }

    /// Replies to a message of the thread: `html` or `text`, and optionally `subject`, `cc`, `bcc`,
    /// `reply_all` and `attachments`. Needs a live key.
    pub async fn reply(
        &self,
        inbox_id: &str,
        thread_id: &str,
        email_id: &str,
        params: impl Serialize,
    ) -> Result<Value> {
        self.client
            .call(
                Method::POST,
                &format!("{}/emails/{}/reply", thread_path(inbox_id, thread_id)?, id(email_id)?),
                params,
            )
            .await
    }

    /// Like [`reply`](Self::reply), with an idempotency key.
    pub async fn reply_with_key(
        &self,
        inbox_id: &str,
        thread_id: &str,
        email_id: &str,
        params: impl Serialize,
        idempotency_key: &str,
    ) -> Result<Value> {
        self.client
            .call_with_key(
                Method::POST,
                &format!("{}/emails/{}/reply", thread_path(inbox_id, thread_id)?, id(email_id)?),
                params,
                idempotency_key,
            )
            .await
    }

    /// Sends a message of the thread on, with its attachments: `to`, and optionally `cc`, `bcc`,
    /// `subject`, a note in `html` or `text`, and more `attachments`. Needs a live key.
    pub async fn forward(
        &self,
        inbox_id: &str,
        thread_id: &str,
        email_id: &str,
        params: impl Serialize,
    ) -> Result<Value> {
        self.client
            .call(
                Method::POST,
                &format!("{}/emails/{}/forward", thread_path(inbox_id, thread_id)?, id(email_id)?),
                params,
            )
            .await
    }

    /// Like [`forward`](Self::forward), with an idempotency key.
    pub async fn forward_with_key(
        &self,
        inbox_id: &str,
        thread_id: &str,
        email_id: &str,
        params: impl Serialize,
        idempotency_key: &str,
    ) -> Result<Value> {
        self.client
            .call_with_key(
                Method::POST,
                &format!("{}/emails/{}/forward", thread_path(inbox_id, thread_id)?, id(email_id)?),
                params,
                idempotency_key,
            )
            .await
    }

    /// Saves an email to send later: `to`, `cc`, `bcc`, `subject`, `html` or `text`. With `thread_id`
    /// and `reply_to_email_id` it answers that message, `reply_all` too; a message has one draft at a
    /// time, so asking for a second returns the first.
    pub async fn create_draft(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/inboxes/{}/drafts", id(inbox_id)?), params).await
    }

    /// Drafts, last changed first. Takes `thread_id`, `limit` and `offset`.
    pub async fn list_drafts(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/inboxes/{}/drafts", id(inbox_id)?), params).await
    }

    pub async fn get_draft(&self, inbox_id: &str, draft_id: &str) -> Result<Value> {
        self.client.fetch(&draft_path(inbox_id, draft_id)?, ()).await
    }

    /// Changes the fields given; `html` or `text` replaces both.
    pub async fn update_draft(&self, inbox_id: &str, draft_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &draft_path(inbox_id, draft_id)?, params).await
    }

    /// Discards the draft.
    pub async fn delete_draft(&self, inbox_id: &str, draft_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &draft_path(inbox_id, draft_id)?, ()).await
    }

    /// Sends the draft, which is then gone. Needs a live key. A draft is sent once: sending it again
    /// returns the same email. With `expected_updated_at`, its `updated_at` as you last read it, a draft that
    /// was changed after that is not sent (`409 draft_changed`).
    pub async fn send_draft(&self, inbox_id: &str, draft_id: &str, expected_updated_at: Option<&str>) -> Result<Value> {
        let body = expected_updated_at.map(|at| json!({ "expected_updated_at": at }));
        self.client.call(Method::POST, &format!("{}/send", draft_path(inbox_id, draft_id)?), body).await
    }

    /// Attaches a file, up to 20 to a draft, and returns the draft: `filename` and `content`
    /// (Base64), with a `content_type` or, for an inline image, a `content_id`.
    pub async fn add_draft_attachment(&self, inbox_id: &str, draft_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("{}/attachments", draft_path(inbox_id, draft_id)?), params).await
    }

    /// Removes a file from the draft and returns the draft.
    pub async fn delete_draft_attachment(&self, inbox_id: &str, draft_id: &str, attachment_id: &str) -> Result<Value> {
        self.client
            .call(
                Method::DELETE,
                &format!("{}/attachments/{}", draft_path(inbox_id, draft_id)?, id(attachment_id)?),
                (),
            )
            .await
    }

    /// Adds labels to the thread: `{ "labels": ["lbl_…"] }`.
    pub async fn add_thread_labels(&self, inbox_id: &str, thread_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("{}/labels", thread_path(inbox_id, thread_id)?), params).await
    }

    /// Replaces the thread's labels: `{ "labels": ["lbl_…"] }` (`[]` clears them).
    pub async fn set_thread_labels(&self, inbox_id: &str, thread_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PUT, &format!("{}/labels", thread_path(inbox_id, thread_id)?), params).await
    }

    pub async fn remove_thread_label(&self, inbox_id: &str, thread_id: &str, label_id: &str) -> Result<Value> {
        self.client
            .call(Method::DELETE, &format!("{}/labels/{}", thread_path(inbox_id, thread_id)?, id(label_id)?), ())
            .await
    }

    /// The inbox's labels, oldest first, in one list.
    pub async fn list_labels(&self, inbox_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/inboxes/{}/labels", id(inbox_id)?), ()).await
    }

    /// `name`, and `color` as `#RRGGBB` (picked for you when left out).
    pub async fn create_label(&self, inbox_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/inboxes/{}/labels", id(inbox_id)?), params).await
    }

    pub async fn update_label(&self, inbox_id: &str, label_id: &str, params: impl Serialize) -> Result<Value> {
        self.client
            .call(Method::PATCH, &format!("/v1/inboxes/{}/labels/{}", id(inbox_id)?, id(label_id)?), params)
            .await
    }

    /// Deletes the label; it leaves every thread.
    pub async fn delete_label(&self, inbox_id: &str, label_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/inboxes/{}/labels/{}", id(inbox_id)?, id(label_id)?), ()).await
    }
}

fn draft_path(inbox_id: &str, draft_id: &str) -> Result<String> {
    Ok(format!("/v1/inboxes/{}/drafts/{}", id(inbox_id)?, id(draft_id)?))
}

fn thread_path(inbox_id: &str, thread_id: &str) -> Result<String> {
    Ok(format!("/v1/inboxes/{}/threads/{}", id(inbox_id)?, id(thread_id)?))
}

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// The people broadcasts go to (<https://postilon.com/docs/audience>). A contact is named by its ID
/// or its email address.
#[derive(Debug, Clone, Copy)]
pub struct Contacts<'a> {
    pub(crate) client: &'a Postilon,
}

impl Contacts<'_> {
    /// `email`, with optional `first_name`, `last_name`, `language`, `unsubscribed`, `properties`,
    /// `segments` (`[{ "id": "seg_…" }]`) and `topics` (`[{ "id": "top_…", "subscription": "opt_in" }]`).
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/contacts", params).await
    }

    /// Newest first; `q` searches the address and names, `segment_id` keeps one segment's contacts.
    /// Takes `q`, `segment_id`, `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/contacts", params).await
    }

    /// `GET /v1/contacts/export.csv`: every contact as CSV text, oldest first, with one column per property.
    pub async fn export_csv(&self) -> Result<String> {
        self.client.text("/v1/contacts/export.csv", ()).await
    }

    pub async fn get(&self, contact: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/contacts/{}", id(contact)?), ()).await
    }

    /// Changes only the fields given; `properties` are merged, and a `null` value removes one.
    pub async fn update(&self, contact: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/contacts/{}", id(contact)?), params).await
    }

    pub async fn delete(&self, contact: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/contacts/{}", id(contact)?), ()).await
    }

    /// The contact's segments.
    pub async fn list_segments(&self, contact: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/contacts/{}/segments", id(contact)?), ()).await
    }

    pub async fn add_to_segment(&self, contact: &str, segment_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/contacts/{}/segments/{}", id(contact)?, id(segment_id)?), ()).await
    }

    pub async fn remove_from_segment(&self, contact: &str, segment_id: &str) -> Result<Value> {
        self.client
            .call(Method::DELETE, &format!("/v1/contacts/{}/segments/{}", id(contact)?, id(segment_id)?), ())
            .await
    }

    /// The contact's subscription to every topic.
    pub async fn list_topics(&self, contact: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/contacts/{}/topics", id(contact)?), ()).await
    }

    /// The changes of the contact's subscriptions, newest first: when and how it opted in or out.
    /// Takes `limit` and `offset`.
    pub async fn list_consents(&self, contact: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/contacts/{}/consents", id(contact)?), params).await
    }

    /// `{ "topics": [{ "id": "top_…", "subscription": "opt_in" }] }`, or `"opt_out"`.
    pub async fn update_topics(&self, contact: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/contacts/{}/topics", id(contact)?), params).await
    }

    /// `POST /v1/contacts/imports`: imports the text of a CSV with a header row, all or nothing. Takes
    /// `column_map`, `on_conflict` (`upsert` or `skip`), `segments` and `topics`.
    pub async fn import_csv(&self, csv: impl Into<Vec<u8>>, params: impl Serialize) -> Result<Value> {
        self.client.import("/v1/contacts/imports", "contacts.csv", csv.into(), params).await
    }

    /// Recent imports.
    pub async fn list_imports(&self) -> Result<Value> {
        self.client.fetch("/v1/contacts/imports", ()).await
    }

    pub async fn get_import(&self, import_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/contacts/imports/{}", id(import_id)?), ()).await
    }
}

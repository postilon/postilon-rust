use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// Addresses the workspace no longer sends to.
#[derive(Debug, Clone, Copy)]
pub struct Suppressions<'a> {
    pub(crate) client: &'a Postilon,
}

impl Suppressions<'_> {
    /// Takes `q` (addresses that contain a text), `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/suppressions", params).await
    }

    /// `email_address`, with optional `reason` (default `manual`) and `stream` (left out: every stream).
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/suppressions", params).await
    }

    /// `POST /v1/suppressions/import`: adds the addresses of a CSV, all or nothing. Of its columns, `email`
    /// is needed, and `reason` and `stream` are read; a file with only addresses, one on each line, needs
    /// no header row. Takes `reason` (default `manual`) and `stream`, for rows that have none. Addresses
    /// already on the list stay as they are, and no `suppression.added` events are sent.
    pub async fn import_csv(&self, csv: impl Into<Vec<u8>>, params: impl Serialize) -> Result<Value> {
        self.client.import("/v1/suppressions/import", "suppressions.csv", csv.into(), params).await
    }

    /// `GET /v1/suppressions/export.csv`: every suppression as CSV text, oldest first, with the columns an
    /// import reads.
    pub async fn export_csv(&self) -> Result<String> {
        self.client.text("/v1/suppressions/export.csv", ()).await
    }

    /// Removes a suppression (`sup_…`), so the address can be sent to again.
    pub async fn delete(&self, suppression_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/suppressions/{}", id(suppression_id)?), ()).await
    }
}

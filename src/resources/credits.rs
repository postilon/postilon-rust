use serde::Serialize;
use serde_json::Value;

use crate::client::Postilon;
use crate::Result;

/// The workspace's credits. Credits are bought in the dashboard.
#[derive(Debug, Clone, Copy)]
pub struct Credits<'a> {
    pub(crate) client: &'a Postilon,
}

impl Credits<'_> {
    /// `GET /v1/credits`: `plan` (its `id`, `emails`, `used`, `resets_at`), `credit_balance`, `next_expiry` (`at` and `credits`, or `null`),
    /// `live_sent_24h` (live recipients in the last 24 hours) and `monthly_usage`. Takes `tz`
    /// (an IANA time zone for the months).
    pub async fn get(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/credits", params).await
    }

    /// `GET /v1/credits/ledger`: every change of the balance, newest first.
    /// Takes `limit` and `offset`.
    pub async fn list_ledger(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/credits/ledger", params).await
    }
}

use serde::Serialize;
use serde_json::Value;

use crate::client::Postilon;
use crate::Result;

/// The workspace's sending statistics.
#[derive(Debug, Clone, Copy)]
pub struct Analytics<'a> {
    pub(crate) client: &'a Postilon,
}

impl Analytics<'_> {
    /// `GET /v1/analytics`: the workspace's emails per day, with `series`, `totals`, `rates`,
    /// `domains`, `providers` (per mailbox provider), `tags`, `templates`, `links` (clicks per link)
    /// and `bounces`. Takes `days` (default 30, at most 366) or `from` and `to`
    /// (`YYYY-MM-DD`), `tz` (an IANA time zone), and the filters `status`, `source`, `stream`,
    /// `domain`, `tag` (`name:value`, or a name) and `template_id`.
    pub async fn get(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/analytics", params).await
    }
}

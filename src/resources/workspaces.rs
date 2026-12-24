use serde::Serialize;
use serde_json::Value;

use crate::client::Postilon;
use crate::Result;

/// The workspace the API key belongs to.
#[derive(Debug, Clone, Copy)]
pub struct Workspaces<'a> {
    pub(crate) client: &'a Postilon,
}

impl Workspaces<'_> {
    /// `GET /v1/workspaces/usage`: `domains`, `domains_limit` (`-1` for no limit),
    /// `api_rate_limit` (requests per second), `members` and `invited`.
    pub async fn usage(&self) -> Result<Value> {
        self.client.fetch("/v1/workspaces/usage", ()).await
    }

    /// `GET /v1/workspaces/audit-log`: who changed what, and who signed in, newest first; kept for a
    /// year. Takes `type` (the part of the action before the dot), `actor` (a user ID, or `api`),
    /// `days` (1, 7, 30, 90 or 365), `from`, `to`, `tz`, `limit` and `offset`. Needs a key with the
    /// scope `custom` and the permission `audit_log: read`, which an Owner or Admin makes in the dashboard.
    pub async fn list_audit_log(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/workspaces/audit-log", params).await
    }
}

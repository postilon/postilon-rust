use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::Postilon;
use crate::Result;

/// The marketing plan's usage, and the settings broadcasts share.
#[derive(Debug, Clone, Copy)]
pub struct Marketing<'a> {
    pub(crate) client: &'a Postilon,
}

impl Marketing<'_> {
    /// Contacts, segments and broadcast emails this month against the plan,
    /// `automation_runs_this_month`, `card_saved` and `available`.
    pub async fn usage(&self) -> Result<Value> {
        self.client.fetch("/v1/marketing/usage", ()).await
    }

    /// The postal address broadcasts show (`postal_address`), and the most marketing emails a contact
    /// gets (`contact_limit`, `null` for no limit).
    pub async fn get_settings(&self) -> Result<Value> {
        self.client.fetch("/v1/marketing/settings", ()).await
    }

    /// Changes the `postal_address` or the `contact_limit`, such as `{"emails": 3, "days": 7}`; one left
    /// out stays as it is.
    pub async fn update_settings(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PUT, "/v1/marketing/settings", params).await
    }
}

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use crate::client::{id, Postilon};
use crate::Result;

/// The domains the workspace sends from, and their DNS records.
#[derive(Debug, Clone, Copy)]
pub struct Domains<'a> {
    pub(crate) client: &'a Postilon,
}

impl Domains<'_> {
    pub async fn create(&self, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::POST, "/v1/domains", params).await
    }

    /// Takes `limit` and `offset`.
    pub async fn list(&self, params: impl Serialize) -> Result<Value> {
        self.client.fetch("/v1/domains", params).await
    }

    pub async fn get(&self, domain_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/domains/{}", id(domain_id)?), ()).await
    }

    /// Checks the domain's DNS records now.
    pub async fn verify(&self, domain_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/domains/{}/verify", id(domain_id)?), ()).await
    }

    /// `links` at which the owner of the domain approves adding its missing DNS records, when its DNS is
    /// at Cloudflare; `supported` is false otherwise.
    pub async fn get_connect_link(&self, domain_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/domains/{}/connect-link", id(domain_id)?), ()).await
    }

    /// The records DNS does not have yet as a zone file (BIND's format), to import at a DNS provider.
    pub async fn get_zone_file(&self, domain_id: &str) -> Result<String> {
        self.client.text(&format!("/v1/domains/{}/zone-file", id(domain_id)?), ()).await
    }

    /// `GET /v1/domains/{id}/dmarc`: what mail providers reported about the mail sent in the domain's
    /// name, by sender, and its DMARC record. Takes `days`: 7, 30 (the default) or 90.
    pub async fn get_dmarc_report(&self, domain_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.fetch(&format!("/v1/domains/{}/dmarc", id(domain_id)?), params).await
    }

    /// Turns open or click tracking on or off, or inbound email (`inbound_domain`, `""` for off).
    pub async fn update(&self, domain_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PATCH, &format!("/v1/domains/{}", id(domain_id)?), params).await
    }

    pub async fn delete(&self, domain_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/domains/{}", id(domain_id)?), ()).await
    }

    /// `GET /v1/domains/{id}/tracking`: the custom tracking subdomain, with `hostname`, `status`
    /// (`pending`, `active` or `failed`), `record` (the CNAME to add) and `error`.
    pub async fn get_tracking(&self, domain_id: &str) -> Result<Value> {
        self.client.fetch(&format!("/v1/domains/{}/tracking", id(domain_id)?), ()).await
    }

    /// `PUT /v1/domains/{id}/tracking`: sets the tracking subdomain, such as `{ "subdomain": "links" }`.
    pub async fn set_tracking(&self, domain_id: &str, params: impl Serialize) -> Result<Value> {
        self.client.call(Method::PUT, &format!("/v1/domains/{}/tracking", id(domain_id)?), params).await
    }

    /// Checks the tracking subdomain's CNAME again now.
    pub async fn verify_tracking(&self, domain_id: &str) -> Result<Value> {
        self.client.call(Method::POST, &format!("/v1/domains/{}/tracking/verify", id(domain_id)?), ()).await
    }

    pub async fn delete_tracking(&self, domain_id: &str) -> Result<Value> {
        self.client.call(Method::DELETE, &format!("/v1/domains/{}/tracking", id(domain_id)?), ()).await
    }
}

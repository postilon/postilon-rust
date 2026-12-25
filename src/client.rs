use std::fmt;
use std::time::Duration;

use reqwest::header::{HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use reqwest::{multipart, redirect, Method, RequestBuilder, Response, Url};
use serde::Serialize;
use serde_json::Value;

use crate::resources::*;
use crate::{ApiError, Error, Result};

/// This library's version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The API's address.
pub const DEFAULT_BASE_URL: &str = "https://api.postilon.com";

/// Client for the Postilon API. Fields have the API's own names, given as anything that `serde` can
/// serialize, such as `json!({ … })`, or `()` for none; methods return the JSON answer as a [`Value`].
/// Make one client and share it: a clone uses the same connections.
#[derive(Clone)]
pub struct Postilon {
    http: reqwest::Client,
    base_url: String,
    authorization: HeaderValue,
}

impl Postilon {
    /// A client with a `ps_live_…` or `ps_test_…` key and a timeout of 30 seconds.
    pub fn new(api_key: impl AsRef<str>) -> Result<Self> {
        Self::with_options(api_key, DEFAULT_BASE_URL, Duration::from_secs(30))
    }

    /// A client for another API address. `timeout` is for a whole call, from connecting to the end of the
    /// answer.
    pub fn with_options(api_key: impl AsRef<str>, base_url: &str, timeout: Duration) -> Result<Self> {
        let api_key = api_key.as_ref();
        if api_key.trim().is_empty() {
            return Err(Error::Invalid("Postilon: an API key is required (ps_live_… or ps_test_…).".to_owned()));
        }
        let mut authorization = HeaderValue::from_str(&format!("Bearer {api_key}"))
            .map_err(|_| Error::Invalid("Postilon: the API key has characters a key cannot have.".to_owned()))?;
        authorization.set_sensitive(true);
        let http = reqwest::Client::builder()
            .user_agent(concat!("postilon-rust/", env!("CARGO_PKG_VERSION")))
            .timeout(timeout)
            .redirect(redirect::Policy::none())
            .build()?;
        Ok(Postilon { http, base_url: base_url.trim_end_matches('/').to_owned(), authorization })
    }

    /// The workspace's sending statistics.
    pub fn analytics(&self) -> Analytics<'_> {
        Analytics { client: self }
    }

    /// API keys of the workspace. A key cannot create one that may do more than itself.
    pub fn api_keys(&self) -> ApiKeys<'_> {
        ApiKeys { client: self }
    }

    /// Emails sent on their own when an event, segment or property change starts a run (<https://postilon.com/docs/automations>).
    pub fn automations(&self) -> Automations<'_> {
        Automations { client: self }
    }

    /// Marketing email to a segment of contacts (<https://postilon.com/docs/broadcasts>).
    pub fn broadcasts(&self) -> Broadcasts<'_> {
        Broadcasts { client: self }
    }

    /// The workspace's own contact fields (<https://postilon.com/docs/audience#properties>).
    pub fn contact_properties(&self) -> ContactProperties<'_> {
        ContactProperties { client: self }
    }

    /// The people broadcasts go to (<https://postilon.com/docs/audience>). A contact is named by its ID or its email address.
    pub fn contacts(&self) -> Contacts<'_> {
        Contacts { client: self }
    }

    /// The workspace's credits. Credits are bought in the dashboard.
    pub fn credits(&self) -> Credits<'_> {
        Credits { client: self }
    }

    /// The domains the workspace sends from, and their DNS records.
    pub fn domains(&self) -> Domains<'_> {
        Domains { client: self }
    }

    /// Sending email, and the emails sent.
    pub fn emails(&self) -> Emails<'_> {
        Emails { client: self }
    }

    /// Custom events that start automations (<https://postilon.com/docs/automations>). An event is named by its ID or name.
    pub fn events(&self) -> Events<'_> {
        Events { client: self }
    }

    /// Files kept for attaching to many emails.
    pub fn files(&self) -> Files<'_> {
        Files { client: self }
    }

    /// Signup forms that add people to the Audience (<https://postilon.com/docs/forms>).
    pub fn forms(&self) -> Forms<'_> {
        Forms { client: self }
    }

    /// Rules that forward received email (<https://postilon.com/docs/inbound#forwarding>). Changing them needs a live key.
    pub fn forwarding_rules(&self) -> ForwardingRules<'_> {
        ForwardingRules { client: self }
    }

    /// Email received on an inbound domain (<https://postilon.com/docs/inbound>).
    pub fn inbound(&self) -> Inbound<'_> {
        Inbound { client: self }
    }

    /// Mailboxes on an inbound domain, with threads to read, label and answer (<https://postilon.com/docs/inboxes>). `inbox_id` is the inbox's ID (`ibx_…`) or its address.
    pub fn inboxes(&self) -> Inboxes<'_> {
        Inboxes { client: self }
    }

    /// The marketing plan's usage, and the settings broadcasts share.
    pub fn marketing(&self) -> Marketing<'_> {
        Marketing { client: self }
    }

    /// Groups of contacts that broadcasts go to (<https://postilon.com/docs/audience#segments>).
    pub fn segments(&self) -> Segments<'_> {
        Segments { client: self }
    }

    /// Sending streams keep kinds of email apart, such as receipts and password resets, each with its own suppressions. `transactional` is the default stream and cannot be changed or deleted.
    pub fn streams(&self) -> Streams<'_> {
        Streams { client: self }
    }

    /// Addresses the workspace no longer sends to.
    pub fn suppressions(&self) -> Suppressions<'_> {
        Suppressions { client: self }
    }

    /// Templates with a draft and published versions.
    pub fn templates(&self) -> Templates<'_> {
        Templates { client: self }
    }

    /// The kinds of email contacts subscribe to or leave (<https://postilon.com/docs/audience#topics>).
    pub fn topics(&self) -> Topics<'_> {
        Topics { client: self }
    }

    /// Endpoints that receive the workspace's events.
    pub fn webhooks(&self) -> Webhooks<'_> {
        Webhooks { client: self }
    }

    /// The workspace the API key belongs to.
    pub fn workspaces(&self) -> Workspaces<'_> {
        Workspaces { client: self }
    }

    /// A GET request with `query` in the address; the JSON answer.
    pub(crate) async fn fetch(&self, path: &str, query: impl Serialize) -> Result<Value> {
        object(self.get(path, query)?).await
    }

    pub(crate) async fn text(&self, path: &str, query: impl Serialize) -> Result<String> {
        Ok(String::from_utf8_lossy(&self.bytes(path, query).await?).into_owned())
    }

    pub(crate) async fn bytes(&self, path: &str, query: impl Serialize) -> Result<Vec<u8>> {
        Ok(send(self.get(path, query)?).await?.bytes().await?.to_vec())
    }

    /// A request with `body` as JSON; without a body when it is `()`.
    pub(crate) async fn call(&self, method: Method, path: &str, body: impl Serialize) -> Result<Value> {
        object(self.with_json(method, path, body)?).await
    }

    pub(crate) async fn call_with_key(
        &self,
        method: Method,
        path: &str,
        body: impl Serialize,
        key: &str,
    ) -> Result<Value> {
        object(self.with_json(method, path, body)?.header("Idempotency-Key", key)).await
    }

    pub(crate) async fn batch(
        &self,
        body: impl Serialize,
        key: Option<&str>,
        validation: Option<&str>,
    ) -> Result<Value> {
        let mut request = self.with_json(Method::POST, "/v1/emails/batch", body)?;
        if let Some(key) = key {
            request = request.header("Idempotency-Key", key);
        }
        if let Some(validation) = validation {
            request = request.header("X-Batch-Validation", validation);
        }
        object(request).await
    }

    /// Sends a CSV as the file `name`, with `fields` as the form's other fields.
    pub(crate) async fn import(
        &self,
        path: &str,
        name: &'static str,
        csv: Vec<u8>,
        fields: impl Serialize,
    ) -> Result<Value> {
        let mut form = multipart::Form::new();
        for (field, value) in pairs(fields)? {
            form = form.text(field, plain(value));
        }
        let file = multipart::Part::bytes(csv).file_name(name).mime_str("text/csv")?;
        object(self.request(Method::POST, self.url(path)?).multipart(form.part("file", file))).await
    }

    fn url(&self, path: &str) -> Result<Url> {
        Url::parse(&format!("{}{path}", self.base_url))
            .map_err(|e| Error::Invalid(format!("Postilon: the API address: {e}")))
    }

    fn request(&self, method: Method, url: Url) -> RequestBuilder {
        self.http
            .request(method, url)
            .header(AUTHORIZATION, self.authorization.clone())
            .header(ACCEPT, "application/json")
    }

    fn get(&self, path: &str, query: impl Serialize) -> Result<RequestBuilder> {
        let mut url = self.url(path)?;
        let query = pairs(query)?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query.into_iter().map(|(name, value)| (name, plain(value))));
        }
        Ok(self.request(Method::GET, url))
    }

    fn with_json(&self, method: Method, path: &str, body: impl Serialize) -> Result<RequestBuilder> {
        let request = self.request(method, self.url(path)?);
        Ok(match to_value(body)? {
            Value::Null => request,
            body => request.header(CONTENT_TYPE, "application/json").body(body.to_string()),
        })
    }
}

/// The API key stays out of logs.
impl fmt::Debug for Postilon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Postilon").field("base_url", &self.base_url).finish_non_exhaustive()
    }
}

async fn send(request: RequestBuilder) -> Result<Response> {
    let response = request.send().await?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let headers = response.headers().clone();
    Err(Error::Api(ApiError::new(status, &headers, &response.bytes().await?)))
}

async fn object(request: RequestBuilder) -> Result<Value> {
    let response = send(request).await?;
    let status = response.status();
    match serde_json::from_slice(&response.bytes().await?) {
        Ok(answer @ Value::Object(_)) => Ok(answer),
        _ => Err(Error::Api(ApiError::http(status, "The answer is not a JSON object".to_owned()))),
    }
}

pub(crate) fn to_value(params: impl Serialize) -> Result<Value> {
    serde_json::to_value(params)
        .map_err(|e| Error::Invalid(format!("Postilon: the fields cannot be written as JSON: {e}")))
}

/// The fields of an object, without those that are null.
fn pairs(params: impl Serialize) -> Result<Vec<(String, Value)>> {
    match to_value(params)? {
        Value::Null => Ok(Vec::new()),
        Value::Object(fields) => Ok(fields.into_iter().filter(|(_, value)| !value.is_null()).collect()),
        _ => Err(Error::Invalid(
            "Postilon: the parameters must be an object, such as json!({ \"limit\": 10 }), or ().".to_owned(),
        )),
    }
}

/// A string as it is, anything else as JSON.
fn plain(value: Value) -> String {
    match value {
        Value::String(text) => text,
        value => value.to_string(),
    }
}

/// An ID, name or address as one segment of a path. Without one, the path would name the whole collection.
pub(crate) fn id(value: &str) -> Result<String> {
    if matches!(value, "" | "." | "..") {
        return Err(Error::Invalid("Postilon: an ID is required".to_owned()));
    }
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    Ok(out)
}

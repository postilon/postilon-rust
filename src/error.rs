use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::HeaderMap;
use reqwest::StatusCode;
use serde_json::Value;

/// The result of every call.
pub type Result<T> = std::result::Result<T, Error>;

/// Why a call failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with an error.
    Api(ApiError),
    /// The request did not get an answer, such as a network failure or a timeout.
    Http(reqwest::Error),
    /// The request was not made, because an ID or its fields cannot be sent.
    Invalid(String),
}

/// An error answered by the API. The [codes](https://postilon.com/docs/errors) are in the docs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApiError {
    /// The HTTP status, such as 403.
    pub status: u16,
    /// The error's code, such as `domain_not_verified`; `http_error` when the answer was not a Postilon error.
    pub code: String,
    /// What went wrong, for people.
    pub message: String,
    /// For `429 rate_limit_exceeded`: when the rate limit window resets, to try again after.
    pub rate_limit_reset: Option<SystemTime>,
}

impl ApiError {
    pub(crate) fn new(status: StatusCode, headers: &HeaderMap, body: &[u8]) -> Self {
        let answer: Value = serde_json::from_slice(body).unwrap_or_default();
        let error = &answer["error"];
        let Some(code) = error["code"].as_str() else {
            return Self::http(status, format!("HTTP {}", status.as_u16()));
        };
        let rate_limit_reset = headers
            .get("x-ratelimit-reset")
            .filter(|_| status == StatusCode::TOO_MANY_REQUESTS && code == "rate_limit_exceeded")
            .and_then(|value| value.to_str().ok()?.parse().ok())
            .and_then(|seconds| UNIX_EPOCH.checked_add(Duration::from_secs(seconds)));
        ApiError {
            status: status.as_u16(),
            code: code.to_owned(),
            message: match error["message"].as_str() {
                Some(message) if !message.is_empty() => message.to_owned(),
                _ => format!("HTTP {}", status.as_u16()),
            },
            rate_limit_reset,
        }
    }

    pub(crate) fn http(status: StatusCode, message: String) -> Self {
        ApiError { status: status.as_u16(), code: "http_error".to_owned(), message, rate_limit_reset: None }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", self.status, self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(e) => e.fmt(f),
            Error::Http(e) => e.fmt(f),
            Error::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Http(e) => e.source(),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Error::Http(e)
    }
}

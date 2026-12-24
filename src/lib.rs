//! Client for the [Postilon](https://postilon.com) transactional email API.
//!
//! ```no_run
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use postilon::Postilon;
//! use serde_json::json;
//!
//! let postilon = Postilon::new(std::env::var("POSTILON_API_KEY")?)?;
//! let email = postilon
//!     .emails()
//!     .send(json!({ "from": "Acme <hello@acme.com>", "to": "jane@example.com", "subject": "Hi", "text": "Hello" }))
//!     .await?;
//! println!("{}", email["id"]);
//! # Ok(())
//! # }
//! ```
//!
//! [`Postilon`] has a method for each part of the API, listed in [`resources`]. Fields have the names of the
//! [API reference](https://postilon.com/docs/api). A call that fails returns an [`Error`]; [`webhook`] checks
//! the signature of webhook requests.
#![forbid(unsafe_code)]

mod client;
mod error;
pub mod resources;
pub mod webhook;

pub use client::{Postilon, DEFAULT_BASE_URL, VERSION};
pub use error::{ApiError, Error, Result};

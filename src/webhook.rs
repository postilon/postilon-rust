//! Checks that a webhook request comes from Postilon.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// Like [`verify_signature_within`], with a tolerance of 5 minutes.
pub fn verify_signature(raw_body: &[u8], header: &str, secret: &str) -> bool {
    verify_signature_within(raw_body, header, secret, Duration::from_secs(300))
}

/// Checks the `X-Postilon-Signature` header of a webhook request, `t=<unix>,v1=<hex>`, where `v1` is the
/// HMAC-SHA256 of `"<t>.<raw body>"` keyed with the endpoint's signing secret. Pass the body exactly as
/// received, before any JSON parsing. Returns `false` for a malformed header, a wrong signature or a
/// timestamp further than `tolerance` from now.
pub fn verify_signature_within(raw_body: &[u8], header: &str, secret: &str, tolerance: Duration) -> bool {
    let field = |name| header.split(',').filter_map(move |part| part.trim().strip_prefix(name));
    let Some(timestamp) = field("t=").next_back() else { return false };
    let Ok(sent) = timestamp.parse::<u64>() else { return false };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if secret.is_empty() || now.abs_diff(sent) > tolerance.as_secs() {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else { return false };
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(raw_body);
    // verify_slice compares in constant time.
    field("v1=").filter_map(unhex).any(|signature| mac.clone().verify_slice(&signature).is_ok())
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits: Option<Vec<u32>> = text.chars().map(|c| c.to_digit(16)).collect();
    let digits = digits.filter(|digits| digits.len() % 2 == 0)?;
    Some(digits.chunks(2).map(|pair| (pair[0] * 16 + pair[1]) as u8).collect())
}

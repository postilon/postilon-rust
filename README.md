# postilon

Rust client for the [Postilon](https://postilon.com) transactional email API. Async, on [`reqwest`](https://docs.rs/reqwest) and Tokio; Rust 1.85 or later.

Full API documentation: [postilon.com/docs](https://postilon.com/docs).

## Install

```bash
cargo add postilon serde_json
cargo add tokio --features macros,rt-multi-thread
```

## Send an email

Create an API key in the dashboard under **API Keys**, and keep it in an environment variable.

```rust
use postilon::Postilon;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let postilon = Postilon::new(std::env::var("POSTILON_API_KEY")?)?;

    let email = postilon
        .emails()
        .send(json!({
            "from": "Acme <hello@acme.com>",
            "to": "jane@example.com",
            "subject": "Your sign-in code",
            "html": "<p>Your code is <strong>482913</strong>.</p>",
            "text": "Your code is 482913."
        }))
        .await?;
    println!("{}", email["id"]); // "msg_…"
    Ok(())
}
```

Fields have the API's own names, given as `json!` or as any type of yours that implements `serde::Serialize`. `send` takes every field of [`POST /v1/emails`](https://postilon.com/docs/sending): `cc`, `bcc`, `reply_to` (one address or a list), `headers`, `tags`, `attachments`, `template_id` with `variables` or, as in Resend, `template` with an `id` and `variables`, `scheduled_at` and `stream`.

Methods return the JSON answer as a [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html): `email["id"].as_str()`, or `serde_json::from_value` for a type of your own.

Make one client and share it; a clone uses the same connections. `Postilon::with_options(key, "http://localhost:8080", Duration::from_secs(10))` changes the API address and the time a call may take (30 seconds by default).

## Test keys

`ps_test_…` keys are for development: emails are accepted, rendered and reported like real ones, but nothing is delivered and nothing counts toward your plan, and any `from` address works. `ps_live_…` keys send real mail from a [verified domain](https://postilon.com/docs/domains).

## Idempotency

Pass an idempotency key, such as the order or event ID the email is for, so a retried request never sends twice:

```rust
postilon
    .emails()
    .send_with_key(
        json!({ "from": "billing@acme.com", "to": "jane@example.com", "subject": "Receipt for order #123", "text": "Thanks." }),
        "receipt-order-123",
    )
    .await?;
```

A retry with the same key and body returns the original response. The same key with a different body fails with `409 idempotency_key_reused`, so use one key per email.

## Errors

A call that fails returns an `Error`: `Error::Api` when the API answered with an error, with the HTTP status, the code and the message ([list of codes](https://postilon.com/docs/errors)); `Error::Http` for a network failure or a timeout; `Error::Invalid` when the request could not be made, such as with an empty ID. The client never sends an email again by itself.

```rust
use postilon::Error;

let email = json!({ "from": "hello@acme.com", "to": "jane@example.com", "subject": "Hi", "text": "Hi" });
match postilon.emails().send(email).await {
    Ok(email) => println!("sent {}", email["id"]),
    // e.rate_limit_reset is when the window resets
    Err(Error::Api(e)) if e.code == "rate_limit_exceeded" => println!("try again at {:?}", e.rate_limit_reset),
    Err(e) => eprintln!("{e}"), // 403 domain_not_verified: …
}
```

## Batch and scheduling

`send_batch` sends up to 1,000 emails in one request, all or nothing. Give a list of emails, or shared content with a `batch` of recipients. `send_batch_with` adds an idempotency key and a validation mode:

```rust
let result = postilon
    .emails()
    .send_batch_with(
        json!([
            { "from": "Acme <hello@acme.com>", "to": "jane@example.com", "subject": "Your receipt", "html": "<p>Thanks.</p>" },
            { "from": "Acme <news@acme.com>", "to": "omar@example.com", "template_id": "tmpl_…", "scheduled_at": "tomorrow at 9am" }
        ]),
        Some("receipts-2026-12-24"),
        Some("permissive"), // leaves out an email that fails a check and sends the others
    )
    .await?;
println!("{} {}", result["data"], result["errors"]); // an ID per accepted email; the index and message of those left out
```

`scheduled_at` is an RFC 3339 time or a phrase such as `"in 1 hour"`, at most 30 days ahead. `emails().update(id, json!({ "scheduled_at": … }))` moves a scheduled email and `emails().cancel(id)` cancels it.

## Attachments

The API takes files in Base64, for example with the [`base64`](https://docs.rs/base64) crate:

```rust
use base64::{prelude::BASE64_STANDARD, Engine};

let file = postilon
    .files()
    .upload(json!({
        "filename": "terms.pdf",
        "content_type": "application/pdf",
        "content": BASE64_STANDARD.encode(std::fs::read("terms.pdf")?)
    }))
    .await?;

postilon
    .emails()
    .send(json!({
        "from": "Acme <hello@acme.com>",
        "to": "jane@example.com",
        "subject": "Welcome",
        "html": "<img src=\"cid:logo\" alt=\"Acme\">",
        "attachments": [
            { "file_id": file["id"] },
            {
                "filename": "logo.png",
                "content_type": "image/png",
                "content": BASE64_STANDARD.encode(std::fs::read("logo.png")?),
                "content_id": "logo"
            }
        ]
    }))
    .await?;
```

An attachment can also be the public URL of a file: `{ "path": "https://acme.com/terms.pdf" }`.

## Verify webhooks

Each webhook request carries `X-Postilon-Signature: t=<unix>,v1=<hex>`. Verify it against the **raw** body, before any JSON parsing, with the endpoint's signing secret (`whsec_…`, returned when the endpoint is created):

```rust
use postilon::webhook;

/// The event, or nothing when the request is not from Postilon.
fn postilon_event(raw_body: &[u8], signature: &str, secret: &str) -> Option<serde_json::Value> {
    if !webhook::verify_signature(raw_body, signature, secret) {
        return None; // answer with 400
    }
    // event["type"] is "email.bounced", …; event["data"] has the email
    serde_json::from_slice(raw_body).ok()
}
```

Signatures older than 5 minutes are refused; `verify_signature_within` takes another tolerance. Take the body as bytes, such as `axum::body::Bytes` in Axum or `web::Bytes` in Actix Web.

Answer with a `2xx` within 8 seconds and do slow work afterwards. Events can arrive more than once and out of order, so use the event's `id` to ignore duplicates. See [Webhooks](https://postilon.com/docs/webhooks).

## Resources

| Resource | Methods |
| --- | --- |
| `emails()` | `send(params)`, `send_with_key(params, idempotency_key)`, `send_batch(emails)`, `send_batch_with(emails, idempotency_key, batch_validation)`, `get(email_id)`, `list(params)`, `list_events(params)` (the events of all emails, for a warehouse), `update(email_id, params)`, `cancel(email_id)`, `resend(email_id, params)` and `resend_with_key(email_id, params, idempotency_key)` ([send an email again](https://postilon.com/docs/sending#send-an-email-again)), `check(params)`, `validate(email)` and `validate_batch(emails)` (whether an address can receive mail; 40 credits each), `share(email_id)` (a link that shows the email for 48 hours), `export_csv(params)` |
| `domains()` | `create(params)`, `list(params)`, `get(domain_id)`, `verify(domain_id)`, `get_connect_link(domain_id)`, `get_zone_file(domain_id)`, `get_dmarc_report(domain_id, params)`, `update(domain_id, params)`, `delete(domain_id)`, `get_tracking(domain_id)`, `set_tracking(domain_id, params)`, `verify_tracking(domain_id)`, `delete_tracking(domain_id)` |
| `templates()` | `create(params)`, `list(params)`, `get(template_id)`, `update(template_id, params)`, `publish(template_id)`, `duplicate(template_id)`, `list_versions(template_id, params)`, `get_version(template_id, version)`, `restore_version(template_id, version)`, `create_editor_session(template_id, params)` and `delete_editor_session(template_id, session_id)` (your customer edits the template inside your product), `delete(template_id)` |
| `files()` | `upload(params)`, `list(params)`, `delete(file_id)` |
| `suppressions()` | `list(params)`, `create(params)`, `import_csv(csv, params)` and `export_csv()` ([a list as CSV](https://postilon.com/docs/suppressions#import-and-export-a-list)), `delete(suppression_id)` |
| `webhooks()` | `create(params)`, `list(params)`, `get(webhook_id)`, `update(webhook_id, params)`, `delete(webhook_id)`, `test(webhook_id)`, `list_event_types()`, `list_deliveries(params)`, `replay_delivery(delivery_id)`, `replay_failed(webhook_id)`, `rotate_secret(webhook_id, params)` ([change the signing secret](https://postilon.com/docs/webhooks#change-the-secret)) |
| `inbound()` | `list(params)`, `get(inbound_id)`, `attachment(inbound_id, index)`, `raw(inbound_id)`, `forward(inbound_id, params)` and `forward_with_key(…, idempotency_key)` |
| `forwarding_rules()` | `create(params)`, `list()`, `get(rule_id)`, `update(rule_id, params)`, `delete(rule_id)` |
| `streams()` | `list()`, `create(params)`, `get(name)`, `update(name, params)`, `delete(name)` |
| `inboxes()` | `create(params)`, `list()`, `get(inbox_id)`, `update(inbox_id, params)`, `delete(inbox_id)`, `send(inbox_id, params)` and `send_with_key(…, idempotency_key)`, `list_threads(inbox_id, params)`, `search_threads(inbox_id, params)`, `get_thread(inbox_id, thread_id)`, `update_thread(inbox_id, thread_id, params)`, `delete_thread(inbox_id, thread_id)`, `list_thread_emails(inbox_id, thread_id)`, `get_thread_email(inbox_id, thread_id, email_id)`, `reply(inbox_id, thread_id, email_id, params)` and `reply_with_key(…, idempotency_key)`, `forward(inbox_id, thread_id, email_id, params)` and `forward_with_key(…, idempotency_key)`, `create_draft(inbox_id, params)`, `list_drafts(inbox_id, params)`, `get_draft(inbox_id, draft_id)`, `update_draft(inbox_id, draft_id, params)`, `delete_draft(inbox_id, draft_id)`, `send_draft(inbox_id, draft_id, expected_updated_at)`, `add_draft_attachment(inbox_id, draft_id, params)`, `delete_draft_attachment(inbox_id, draft_id, attachment_id)`, `add_thread_labels(inbox_id, thread_id, params)`, `set_thread_labels(inbox_id, thread_id, params)`, `remove_thread_label(inbox_id, thread_id, label_id)`, `list_labels(inbox_id)`, `create_label(inbox_id, params)`, `update_label(inbox_id, label_id, params)`, `delete_label(inbox_id, label_id)` |
| `contacts()` | `create(params)`, `list(params)`, `export_csv()`, `get(contact)`, `update(contact, params)`, `delete(contact)`, `list_segments(contact)`, `add_to_segment(contact, segment_id)`, `remove_from_segment(contact, segment_id)`, `list_topics(contact)`, `list_consents(contact, params)`, `update_topics(contact, params)`, `import_csv(csv, params)`, `list_imports()`, `get_import(import_id)` |
| `contact_properties()` | `create(params)`, `list()`, `get(property_id)`, `update(property_id, params)`, `delete(property_id)` |
| `segments()` | `create(params)`, `list()`, `get(segment_id)`, `preview(conditions)`, `update(segment_id, params)`, `delete(segment_id)`, `list_contacts(segment_id, params)` |
| `topics()` | `create(params)`, `list()`, `get(topic_id)`, `update(topic_id, params)`, `delete(topic_id)` |
| `forms()` | `create(params)`, `list()`, `get(form_id)`, `update(form_id, params)`, `delete(form_id)`, `list_submissions(form_id, params)` |
| `broadcasts()` | `create(params)`, `list(params)`, `get(broadcast_id)`, `update(broadcast_id, params)`, `delete(broadcast_id)`, `send(broadcast_id, params)`, `cancel(broadcast_id)`, `choose_winner(broadcast_id, winner)`, `duplicate(broadcast_id)`, `test(broadcast_id, params)`, `list_recipients(broadcast_id, params)`, `export_recipients_csv(broadcast_id)` |
| `automations()` | `create(params)`, `list(params)`, `get(automation_id)`, `update(automation_id, params)`, `delete(automation_id)`, `duplicate(automation_id)`, `activate(automation_id)`, `pause(automation_id)`, `test_step(automation_id, step_key, params)`, `list_runs(automation_id, params)`, `get_run(automation_id, run_id)`, `cancel_run(automation_id, run_id)`, `retry_run(automation_id, run_id)` |
| `events()` | `send(params)` and `send_with_key(…, idempotency_key)`, `create(params)`, `list()`, `get(event)`, `update(event, params)`, `delete(event)` |
| `analytics()` | `get(params)` |
| `marketing()` | `usage()`, `get_settings()`, `update_settings(params)` |
| `api_keys()` | `create(params)`, `list(params)`, `pause(api_key_id)`, `resume(api_key_id)`, `revoke(api_key_id)`, `delete(api_key_id)` |
| `credits()` | `get(params)`, `list_ledger(params)` |
| `workspaces()` | `usage()`, `list_audit_log(params)` (who changed what; needs a key with `audit_log: read`) |

`params` are the fields or filters of the [API reference](https://postilon.com/docs/api). Give `()` for none, as in `emails().list(())`.

Lists return `object` (`"list"`), `data`, `count`, `total` and `has_more`, and take `limit` (100 by default, at most 1000) and `offset`, newest first. A list method shown without `params` returns everything at once.

```rust
let mut offset = 0;
loop {
    let page = postilon.emails().list(json!({ "status": "bounced", "limit": 100, "offset": offset })).await?;
    for email in page["data"].as_array().into_iter().flatten() {
        println!("{} {}", email["id"], email["to"]);
    }
    offset += page["count"].as_u64().unwrap_or(0);
    if page["has_more"] != true {
        break;
    }
}
```

## Development

`cargo test` runs the tests; `cargo clippy --all-targets` and `cargo fmt --check` must be clean too.

## License

MIT, see [LICENSE](./LICENSE).

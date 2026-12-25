//! The client against an API on localhost that records each request and gives the answer a test sets.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use postilon::{webhook, Error, Postilon, VERSION};
use serde_json::{json, Value};

#[derive(Debug, Clone, Default)]
struct Call {
    verb: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Call {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, value)| value.as_str())
    }

    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_default()
    }

    /// The path, and the query's pairs in one order.
    fn target(path: &str) -> (&str, Vec<&str>) {
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let mut pairs: Vec<_> = query.split('&').collect();
        pairs.sort_unstable();
        (path, pairs)
    }
}

struct Api {
    client: Postilon,
    calls: Arc<Mutex<Vec<Call>>>,
}

impl Api {
    fn answering(status: u16, headers: &str, body: impl Into<Vec<u8>>) -> Api {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        let mut answer = format!("HTTP/1.1 {status} X\r\nConnection: close\r\n{headers}").into_bytes();
        let body = body.into();
        answer.extend(format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes());
        answer.extend(body);
        let calls = Arc::new(Mutex::new(Vec::new()));
        let seen = calls.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                seen.lock().unwrap().push(read(&stream));
                (&stream).write_all(&answer).unwrap();
            }
        });
        Api { client: Postilon::with_options("ps_test_abc123", &url, Duration::from_secs(5)).unwrap(), calls }
    }

    fn ok() -> Api {
        Api::answering(200, "", r#"{"object":"x"}"#)
    }

    fn calls(&self) -> usize {
        self.calls.lock().unwrap().len()
    }

    fn last(&self) -> Call {
        self.calls.lock().unwrap().last().cloned().expect("a request")
    }
}

fn read(stream: &TcpStream) -> Call {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let mut first = line.split(' ').map(str::to_owned);
    let mut call = Call { verb: first.next().unwrap(), path: first.next().unwrap(), ..Call::default() };
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        let Some((name, value)) = line.trim_end().split_once(": ") else { break };
        call.headers.push((name.to_lowercase(), value.to_owned()));
    }
    let length = call.header("content-length").map_or(0, |n| n.parse().unwrap());
    call.body = vec![0; length];
    reader.read_exact(&mut call.body).unwrap();
    call
}

macro_rules! request {
    ($api:ident, $verb:literal, $path:literal, $body:expr, |$client:ident, $params:ident| $call:expr) => {{
        let ($client, body) = (&$api.client, $body);
        #[allow(unused_variables)]
        let $params = &body;
        let before = $api.calls();
        assert_eq!($call.await.unwrap(), json!({ "object": "x" }), "{} {}", $verb, $path);
        assert_eq!($api.calls(), before + 1);
        let call = $api.last();
        assert_eq!((call.verb.as_str(), Call::target(&call.path)), ($verb, Call::target($path)));
        assert_eq!(call.json(), body, "{} {}", $verb, $path);
        assert_eq!(call.header("content-type"), (!body.is_null()).then_some("application/json"), "{} {}", $verb, $path);
    }};
}

#[tokio::test]
async fn every_method_makes_its_request() {
    let api = Api::ok();
    request!(
        api,
        "POST",
        "/v1/emails/batch",
        json!({"from": "a@acme.com", "stream": "receipts", "batch": [{"to": "b@example.com", "variables": {"n": "1", "total": 19.9}}]}),
        |c, p| c.emails().send_batch(p)
    );
    request!(api, "GET", "/v1/emails/msg_1", Value::Null, |c, p| c.emails().get("msg_1"));
    request!(api, "GET", "/v1/emails", Value::Null, |c, p| c.emails().list(()));
    request!(api, "GET", "/v1/emails/events?limit=1000", Value::Null, |c, p| c
        .emails()
        .list_events(json!({"limit": 1000})));
    request!(api, "PATCH", "/v1/emails/msg_1", json!({"scheduled_at": "2026-11-02T09:00:00Z"}), |c, p| c
        .emails()
        .update("msg_1", p));
    request!(api, "POST", "/v1/emails/msg_1/cancel", Value::Null, |c, p| c.emails().cancel("msg_1"));
    request!(api, "POST", "/v1/domains", json!({"domain_name": "acme.com"}), |c, p| c.domains().create(p));
    request!(api, "GET", "/v1/domains", Value::Null, |c, p| c.domains().list(()));
    request!(api, "GET", "/v1/domains/dom_1", Value::Null, |c, p| c.domains().get("dom_1"));
    request!(api, "POST", "/v1/domains/dom_1/verify", Value::Null, |c, p| c.domains().verify("dom_1"));
    request!(api, "PATCH", "/v1/domains/dom_1", json!({"open_tracking_enabled": false}), |c, p| c
        .domains()
        .update("dom_1", p));
    request!(api, "PATCH", "/v1/domains/dom_1", json!({"inbound_domain": "reply.acme.com"}), |c, p| c
        .domains()
        .update("dom_1", p));
    request!(api, "DELETE", "/v1/domains/dom_1", Value::Null, |c, p| c.domains().delete("dom_1"));
    request!(api, "POST", "/v1/emails/validate/batch", json!({"emails": ["bob@acme.com"]}), |c, p| c
        .emails()
        .validate_batch(&["bob@acme.com"]));
    request!(api, "POST", "/v1/emails/msg_1/share", Value::Null, |c, p| c.emails().share("msg_1"));
    request!(api, "GET", "/v1/domains/dom_1/dmarc?days=7", Value::Null, |c, p| c
        .domains()
        .get_dmarc_report("dom_1", json!({"days": 7})));
    request!(api, "POST", "/v1/emails/validate", json!({"email": "bob@acme.com"}), |c, p| c
        .emails()
        .validate("bob@acme.com"));
    request!(api, "POST", "/v1/emails/check", json!({"subject": "Hi", "html": "<p/>"}), |c, p| c.emails().check(p));
    request!(api, "POST", "/v1/templates", json!({"name": "Welcome", "subject_template": "Hi {{ name }}"}), |c, p| c
        .templates()
        .create(p));
    request!(api, "GET", "/v1/templates?limit=5", Value::Null, |c, p| c.templates().list(json!({"limit": 5})));
    request!(api, "GET", "/v1/templates/tmpl_1", Value::Null, |c, p| c.templates().get("tmpl_1"));
    request!(api, "PATCH", "/v1/templates/tmpl_1", json!({"html_template": "<p/>"}), |c, p| c
        .templates()
        .update("tmpl_1", p));
    request!(
        api,
        "PATCH",
        "/v1/templates/tmpl_1",
        json!({"variables": ["name", {"key": "total", "type": "number", "fallback_value": 0}]}),
        |c, p| c.templates().update("tmpl_1", p)
    );
    request!(api, "PATCH", "/v1/templates/tmpl_1", json!({"layout_id": "tmpl_2"}), |c, p| c
        .templates()
        .update("tmpl_1", p));
    request!(api, "POST", "/v1/templates/tmpl_1/publish", Value::Null, |c, p| c.templates().publish("tmpl_1"));
    request!(api, "POST", "/v1/templates/tmpl_1/duplicate", Value::Null, |c, p| c.templates().duplicate("tmpl_1"));
    request!(api, "GET", "/v1/templates/tmpl_1/versions?limit=5", Value::Null, |c, p| c
        .templates()
        .list_versions("tmpl_1", json!({"limit": 5})));
    request!(api, "GET", "/v1/templates/tmpl_1/versions/2", Value::Null, |c, p| c.templates().get_version("tmpl_1", 2));
    request!(api, "POST", "/v1/templates/tmpl_1/versions/2/restore", Value::Null, |c, p| c
        .templates()
        .restore_version("tmpl_1", 2));
    request!(
        api,
        "POST",
        "/v1/templates/tmpl_1/editor-sessions",
        json!({"origins": ["https://app.acme.com"], "customer": "cus_1"}),
        |c, p| c.templates().create_editor_session("tmpl_1", p)
    );
    request!(api, "DELETE", "/v1/templates/tmpl_1/editor-sessions/edt_1", Value::Null, |c, p| c
        .templates()
        .delete_editor_session("tmpl_1", "edt_1"));
    request!(api, "DELETE", "/v1/templates/tmpl_1", Value::Null, |c, p| c.templates().delete("tmpl_1"));
    request!(
        api,
        "POST",
        "/v1/files",
        json!({"filename": "a.pdf", "content_type": "application/pdf", "content": "JVBERi0="}),
        |c, p| c.files().upload(p)
    );
    request!(api, "GET", "/v1/files", Value::Null, |c, p| c.files().list(()));
    request!(api, "DELETE", "/v1/files/file_1", Value::Null, |c, p| c.files().delete("file_1"));
    request!(api, "GET", "/v1/suppressions?offset=100", Value::Null, |c, p| c
        .suppressions()
        .list(json!({"offset": 100})));
    request!(api, "POST", "/v1/suppressions", json!({"email_address": "jane@example.com"}), |c, p| c
        .suppressions()
        .create(p));
    request!(
        api,
        "POST",
        "/v1/suppressions",
        json!({"email_address": "jane@example.com", "reason": "unsubscribe", "stream": "newsletter"}),
        |c, p| c.suppressions().create(p)
    );
    request!(api, "GET", "/v1/suppressions?q=%40acme.com", Value::Null, |c, p| c
        .suppressions()
        .list(json!({ "q": "@acme.com" })));
    request!(api, "POST", "/v1/webhooks/wh_1/replay-failed", Value::Null, |c, p| c.webhooks().replay_failed("wh_1"));
    request!(api, "POST", "/v1/webhooks/wh_1/rotate-secret", Value::Null, |c, p| c
        .webhooks()
        .rotate_secret("wh_1", ()));
    request!(api, "POST", "/v1/webhooks/wh_1/rotate-secret", json!({ "keep_old_hours": 0 }), |c, p| c
        .webhooks()
        .rotate_secret("wh_1", p));
    request!(api, "POST", "/v1/emails/msg_1/resend", Value::Null, |c, p| c.emails().resend("msg_1", ()));
    request!(api, "POST", "/v1/emails/msg_1/resend", json!({ "to": "jane@example.com" }), |c, p| c
        .emails()
        .resend("msg_1", p));
    request!(api, "DELETE", "/v1/suppressions/sup_1", Value::Null, |c, p| c.suppressions().delete("sup_1"));
    request!(
        api,
        "POST",
        "/v1/webhooks",
        json!({"url": "https://acme.com/hook", "subscribed_events": ["inbox.email.received", "*"]}),
        |c, p| c.webhooks().create(p)
    );
    request!(
        api,
        "POST",
        "/v1/webhooks",
        json!({"url": "https://acme.com/hook", "subscribed_events": ["email.bounced"]}),
        |c, p| c.webhooks().create(p)
    );
    request!(api, "GET", "/v1/webhooks", Value::Null, |c, p| c.webhooks().list(()));
    request!(api, "GET", "/v1/webhooks/wh_1", Value::Null, |c, p| c.webhooks().get("wh_1"));
    request!(api, "PATCH", "/v1/webhooks/wh_1", json!({"is_active": false}), |c, p| c.webhooks().update("wh_1", p));
    request!(api, "DELETE", "/v1/webhooks/wh_1", Value::Null, |c, p| c.webhooks().delete("wh_1"));
    request!(api, "POST", "/v1/webhooks/wh_1/test", Value::Null, |c, p| c.webhooks().test("wh_1"));
    request!(api, "GET", "/v1/webhooks/events", Value::Null, |c, p| c.webhooks().list_event_types());
    request!(api, "GET", "/v1/webhooks/deliveries?webhook_id=wh_1", Value::Null, |c, p| c
        .webhooks()
        .list_deliveries(json!({"webhook_id": "wh_1"})));
    request!(api, "POST", "/v1/webhooks/deliveries/whd_1/replay", Value::Null, |c, p| c
        .webhooks()
        .replay_delivery("whd_1"));
    request!(api, "GET", "/v1/streams", Value::Null, |c, p| c.streams().list());
    request!(api, "POST", "/v1/streams", json!({"name": "receipts", "description": "Order receipts"}), |c, p| c
        .streams()
        .create(p));
    request!(api, "GET", "/v1/streams/receipts", Value::Null, |c, p| c.streams().get("receipts"));
    request!(api, "PATCH", "/v1/streams/receipts", json!({"description": "Receipts and invoices"}), |c, p| c
        .streams()
        .update("receipts", p));
    request!(api, "DELETE", "/v1/streams/receipts", Value::Null, |c, p| c.streams().delete("receipts"));
    request!(api, "GET", "/v1/inbound?q=order&limit=10", Value::Null, |c, p| c
        .inbound()
        .list(json!({"q": "order", "limit": 10})));
    request!(api, "POST", "/v1/inbound/inb_1/forward", json!({"to": "jane@example.com"}), |c, p| c
        .inbound()
        .forward("inb_1", p));
    request!(
        api,
        "POST",
        "/v1/forwarding-rules",
        json!({"recipient": "support@reply.acme.com", "forward_to": ["team@acme.com"]}),
        |c, p| c.forwarding_rules().create(p)
    );
    request!(api, "GET", "/v1/forwarding-rules", Value::Null, |c, p| c.forwarding_rules().list());
    request!(api, "GET", "/v1/forwarding-rules/fwd_1", Value::Null, |c, p| c.forwarding_rules().get("fwd_1"));
    request!(api, "PATCH", "/v1/forwarding-rules/fwd_1", json!({"enabled": false}), |c, p| c
        .forwarding_rules()
        .update("fwd_1", p));
    request!(api, "DELETE", "/v1/forwarding-rules/fwd_1", Value::Null, |c, p| c.forwarding_rules().delete("fwd_1"));
    request!(api, "GET", "/v1/inbound/inb_1", Value::Null, |c, p| c.inbound().get("inb_1"));
    request!(api, "GET", "/v1/domains/dom_1/connect-link", Value::Null, |c, p| c.domains().get_connect_link("dom_1"));
    request!(api, "GET", "/v1/domains/dom_1/tracking", Value::Null, |c, p| c.domains().get_tracking("dom_1"));
    request!(api, "PUT", "/v1/domains/dom_1/tracking", json!({"subdomain": "links"}), |c, p| c
        .domains()
        .set_tracking("dom_1", p));
    request!(api, "POST", "/v1/domains/dom_1/tracking/verify", Value::Null, |c, p| c
        .domains()
        .verify_tracking("dom_1"));
    request!(api, "DELETE", "/v1/domains/dom_1/tracking", Value::Null, |c, p| c.domains().delete_tracking("dom_1"));
    request!(
        api,
        "GET",
        "/v1/analytics?from=2026-12-01&to=2026-12-07&tz=Asia%2FJakarta&stream=receipts&domain=acme.com",
        Value::Null,
        |c, p| {
            c.analytics().get(json!({"from": "2026-12-01", "to": "2026-12-07", "tz": "Asia/Jakarta", "stream": "receipts", "domain": "acme.com"}))
        }
    );
    request!(api, "GET", "/v1/analytics?days=7", Value::Null, |c, p| c.analytics().get(json!({"days": 7})));
    request!(
        api,
        "POST",
        "/v1/contacts",
        json!({"email": "jane@example.com", "first_name": "Jane", "properties": {"plan": "pro"}, "segments": [{"id": "seg_1"}], "topics": [{"id": "top_1", "subscription": "opt_in"}]}),
        |c, p| c.contacts().create(p)
    );
    request!(api, "GET", "/v1/contacts?q=jane&segment_id=seg_1&limit=10", Value::Null, |c, p| c
        .contacts()
        .list(json!({"q": "jane", "segment_id": "seg_1", "limit": 10})));
    request!(api, "GET", "/v1/contacts/jane%40example.com", Value::Null, |c, p| c.contacts().get("jane@example.com"));
    request!(api, "GET", "/v1/contacts/con_1", Value::Null, |c, p| c.contacts().get("con_1"));
    request!(api, "PATCH", "/v1/contacts/con_1", json!({"properties": {"plan": null}}), |c, p| c
        .contacts()
        .update("con_1", p));
    request!(api, "DELETE", "/v1/contacts/jane%40example.com", Value::Null, |c, p| c
        .contacts()
        .delete("jane@example.com"));
    request!(api, "GET", "/v1/contacts/con_1/segments", Value::Null, |c, p| c.contacts().list_segments("con_1"));
    request!(api, "POST", "/v1/contacts/con_1/segments/seg_1", Value::Null, |c, p| c
        .contacts()
        .add_to_segment("con_1", "seg_1"));
    request!(api, "DELETE", "/v1/contacts/con_1/segments/seg_1", Value::Null, |c, p| c
        .contacts()
        .remove_from_segment("con_1", "seg_1"));
    request!(api, "GET", "/v1/contacts/con_1/topics", Value::Null, |c, p| c.contacts().list_topics("con_1"));
    request!(api, "GET", "/v1/contacts/con_1/consents?limit=5", Value::Null, |c, p| c
        .contacts()
        .list_consents("con_1", json!({"limit": 5})));
    request!(
        api,
        "PATCH",
        "/v1/contacts/con_1/topics",
        json!({"topics": [{"id": "top_1", "subscription": "opt_out"}]}),
        |c, p| c.contacts().update_topics("con_1", p)
    );
    request!(api, "GET", "/v1/contacts/imports", Value::Null, |c, p| c.contacts().list_imports());
    request!(api, "GET", "/v1/contacts/imports/imp_1", Value::Null, |c, p| c.contacts().get_import("imp_1"));
    request!(
        api,
        "POST",
        "/v1/contact-properties",
        json!({"key": "plan", "type": "string", "fallback_value": "free"}),
        |c, p| c.contact_properties().create(p)
    );
    request!(api, "GET", "/v1/contact-properties", Value::Null, |c, p| c.contact_properties().list());
    request!(api, "GET", "/v1/contact-properties/prop_1", Value::Null, |c, p| c.contact_properties().get("prop_1"));
    request!(api, "PATCH", "/v1/contact-properties/prop_1", json!({"fallback_value": "starter"}), |c, p| c
        .contact_properties()
        .update("prop_1", p));
    request!(api, "DELETE", "/v1/contact-properties/prop_1", Value::Null, |c, p| c
        .contact_properties()
        .delete("prop_1"));
    request!(
        api,
        "POST",
        "/v1/segments/preview",
        json!({"conditions": {"type": "rule", "field": "contact.properties.plan", "operator": "eq", "value": "pro"}}),
        |c, p| c
            .segments()
            .preview(json!({"type": "rule", "field": "contact.properties.plan", "operator": "eq", "value": "pro"}))
    );
    request!(api, "POST", "/v1/segments", json!({"name": "Customers"}), |c, p| c.segments().create(p));
    request!(api, "GET", "/v1/segments", Value::Null, |c, p| c.segments().list());
    request!(api, "GET", "/v1/segments/seg_1", Value::Null, |c, p| c.segments().get("seg_1"));
    request!(api, "PATCH", "/v1/segments/seg_1", json!({"name": "Paying customers"}), |c, p| c
        .segments()
        .update("seg_1", p));
    request!(api, "DELETE", "/v1/segments/seg_1", Value::Null, |c, p| c.segments().delete("seg_1"));
    request!(api, "GET", "/v1/segments/seg_1/contacts?offset=100", Value::Null, |c, p| c
        .segments()
        .list_contacts("seg_1", json!({"offset": 100})));
    request!(
        api,
        "POST",
        "/v1/topics",
        json!({"name": "Product news", "description": "What we ship", "default_subscription": "opt_in", "visibility": "public"}),
        |c, p| c.topics().create(p)
    );
    request!(api, "GET", "/v1/topics", Value::Null, |c, p| c.topics().list());
    request!(api, "GET", "/v1/topics/top_1", Value::Null, |c, p| c.topics().get("top_1"));
    request!(api, "PATCH", "/v1/topics/top_1", json!({"visibility": "private"}), |c, p| c.topics().update("top_1", p));
    request!(api, "POST", "/v1/forms", json!({"name": "Newsletter", "segment_ids": ["seg_1"]}), |c, p| c
        .forms()
        .create(p));
    request!(api, "GET", "/v1/forms", Value::Null, |c, p| c.forms().list());
    request!(api, "GET", "/v1/forms/frm_1", Value::Null, |c, p| c.forms().get("frm_1"));
    request!(api, "PATCH", "/v1/forms/frm_1", json!({"status": "paused"}), |c, p| c.forms().update("frm_1", p));
    request!(api, "DELETE", "/v1/forms/frm_1", Value::Null, |c, p| c.forms().delete("frm_1"));
    request!(api, "GET", "/v1/forms/frm_1/submissions?status=pending", Value::Null, |c, p| c
        .forms()
        .list_submissions("frm_1", json!({"status": "pending"})));
    request!(api, "DELETE", "/v1/topics/top_1", Value::Null, |c, p| c.topics().delete("top_1"));
    request!(api, "GET", "/v1/marketing/usage", Value::Null, |c, p| c.marketing().usage());
    request!(api, "GET", "/v1/marketing/settings", Value::Null, |c, p| c.marketing().get_settings());
    request!(api, "PUT", "/v1/marketing/settings", json!({"postal_address": "Jl. Sudirman 1, Jakarta"}), |c, p| c
        .marketing()
        .update_settings(p));
    request!(
        api,
        "POST",
        "/v1/broadcasts",
        json!({"name": "December news", "from": "Acme <news@acme.com>", "subject": "News", "segment_id": "seg_1", "html": "<a href=\"{{ unsubscribe_url }}\">Unsubscribe</a>", "send": true, "scheduled_at": "2026-12-24T09:00:00+07:00"}),
        |c, p| c.broadcasts().create(p)
    );
    request!(api, "GET", "/v1/broadcasts?limit=20", Value::Null, |c, p| c.broadcasts().list(json!({"limit": 20})));
    request!(api, "GET", "/v1/broadcasts/bc_1", Value::Null, |c, p| c.broadcasts().get("bc_1"));
    request!(api, "PATCH", "/v1/broadcasts/bc_1", json!({"subject": "Our news"}), |c, p| c
        .broadcasts()
        .update("bc_1", p));
    request!(api, "DELETE", "/v1/broadcasts/bc_1", Value::Null, |c, p| c.broadcasts().delete("bc_1"));
    request!(api, "POST", "/v1/broadcasts/bc_1/send", Value::Null, |c, p| c.broadcasts().send("bc_1", ()));
    request!(api, "POST", "/v1/broadcasts/bc_1/send", json!({"scheduled_at": "2026-12-24T09:00:00+07:00"}), |c, p| c
        .broadcasts()
        .send("bc_1", p));
    request!(api, "POST", "/v1/broadcasts/bc_1/cancel", Value::Null, |c, p| c.broadcasts().cancel("bc_1"));
    request!(api, "POST", "/v1/broadcasts/bc_1/winner", json!({"winner": "b"}), |c, p| c
        .broadcasts()
        .choose_winner("bc_1", "b"));
    request!(api, "POST", "/v1/broadcasts/bc_1/duplicate", Value::Null, |c, p| c.broadcasts().duplicate("bc_1"));
    request!(api, "POST", "/v1/broadcasts/bc_1/test", json!({"to": ["you@acme.com"]}), |c, p| c
        .broadcasts()
        .test("bc_1", p));
    request!(api, "GET", "/v1/broadcasts/bc_1/recipients?status=bounced", Value::Null, |c, p| c
        .broadcasts()
        .list_recipients("bc_1", json!({"status": "bounced"})));
    request!(
        api,
        "POST",
        "/v1/automations",
        json!({"name": "Welcome", "trigger": {"type": "event", "event_name": "user.signed_up"}, "steps": [{"key": "wait", "type": "delay", "config": {"duration": "1d"}}], "status": "active"}),
        |c, p| c.automations().create(p)
    );
    request!(api, "GET", "/v1/automations?status=active", Value::Null, |c, p| c
        .automations()
        .list(json!({"status": "active"})));
    request!(api, "GET", "/v1/automations/aut_1", Value::Null, |c, p| c.automations().get("aut_1"));
    request!(api, "PATCH", "/v1/automations/aut_1", json!({"name": "Onboarding"}), |c, p| c
        .automations()
        .update("aut_1", p));
    request!(api, "DELETE", "/v1/automations/aut_1", Value::Null, |c, p| c.automations().delete("aut_1"));
    request!(api, "POST", "/v1/automations/aut_1/duplicate", Value::Null, |c, p| c.automations().duplicate("aut_1"));
    request!(api, "POST", "/v1/automations/aut_1/activate", Value::Null, |c, p| c.automations().activate("aut_1"));
    request!(api, "POST", "/v1/automations/aut_1/pause", Value::Null, |c, p| c.automations().pause("aut_1"));
    request!(
        api,
        "POST",
        "/v1/automations/aut_1/steps/upgrade/test",
        json!({"to": ["you@acme.com"], "payload": {"plan": "free"}}),
        |c, p| c.automations().test_step("aut_1", "upgrade", p)
    );
    request!(
        api,
        "PATCH",
        "/v1/automations/aut_1",
        json!({"steps": [{"key": "is_pro", "type": "condition", "config": {"type": "rule", "field": "event.plan", "operator": "eq", "value": "pro"}, "branches": {"condition_met": [{"key": "has_plan", "type": "condition", "config": {"type": "rule", "field": "contact.plan", "operator": "exists"}, "branches": {"condition_met": [], "condition_not_met": []}}], "condition_not_met": [{"key": "wait", "type": "delay", "config": {"duration": "3 days"}}]}}]}),
        |c, p| c.automations().update("aut_1", p)
    );
    request!(api, "PATCH", "/v1/automations/aut_1", json!({"exit_events": [{"event_name": "order.paid"}]}), |c, p| c
        .automations()
        .update("aut_1", p));
    request!(
        api,
        "PATCH",
        "/v1/automations/aut_1",
        json!({"steps": [{"key": "join", "type": "add_to_segment", "config": {"segment_id": "seg_1"}}, {"key": "mark", "type": "contact_update", "config": {"first_name": "Ann", "properties": {"plan": "pro", "trial_ends": null}}}]}),
        |c, p| c.automations().update("aut_1", p)
    );
    request!(
        api,
        "PATCH",
        "/v1/automations/aut_1",
        json!({"steps": [{"key": "once", "type": "skip_repeats", "config": {"skip": "for", "duration": "7 days"}}, {"key": "wait", "type": "wait_for_event", "config": {"event_name": "order.paid", "timeout": "1 day", "filter_rule": {"type": "rule", "field": "event.order_id", "operator": "eq", "value": {"var": "event.order_id"}}}}, {"key": "save", "type": "contact_update", "config": {"first_name": {"var": "event.first_name"}, "properties": {"plan": {"var": "event.plan"}}}}, {"key": "stop", "type": "topic_update", "config": {"topic_id": "top_1", "subscription": "opt_out"}}, {"key": "remove", "type": "contact_delete", "config": []}]}),
        |c, p| c.automations().update("aut_1", p)
    );
    request!(api, "GET", "/v1/automations/aut_1/runs?status=running%2Cfailed", Value::Null, |c, p| c
        .automations()
        .list_runs("aut_1", json!({"status": "running,failed"})));
    request!(api, "GET", "/v1/automations/aut_1/runs/run_1", Value::Null, |c, p| c
        .automations()
        .get_run("aut_1", "run_1"));
    request!(api, "POST", "/v1/automations/aut_1/runs/run_1/cancel", Value::Null, |c, p| c
        .automations()
        .cancel_run("aut_1", "run_1"));
    request!(api, "POST", "/v1/automations/aut_1/runs/run_1/retry", Value::Null, |c, p| c
        .automations()
        .retry_run("aut_1", "run_1"));
    request!(
        api,
        "POST",
        "/v1/events/send",
        json!({"event": "user.signed_up", "email": "jane@example.com", "payload": {"plan": "pro"}}),
        |c, p| c.events().send(p)
    );
    request!(api, "POST", "/v1/events", json!({"name": "user.signed_up", "schema": {"plan": "string"}}), |c, p| c
        .events()
        .create(p));
    request!(api, "GET", "/v1/events", Value::Null, |c, p| c.events().list());
    request!(api, "GET", "/v1/events/user.signed_up", Value::Null, |c, p| c.events().get("user.signed_up"));
    request!(api, "PATCH", "/v1/events/evt_1", json!({"schema": {"plan": "string", "seats": "number"}}), |c, p| c
        .events()
        .update("evt_1", p));
    request!(api, "DELETE", "/v1/events/evt_1", Value::Null, |c, p| c.events().delete("evt_1"));
    request!(
        api,
        "POST",
        "/v1/inboxes",
        json!({"email_address": "support@reply.acme.com", "name": "Support", "from_name": "Acme Support"}),
        |c, p| c.inboxes().create(p)
    );
    request!(api, "GET", "/v1/inboxes", Value::Null, |c, p| c.inboxes().list());
    request!(api, "GET", "/v1/inboxes/support%40reply.acme.com", Value::Null, |c, p| c
        .inboxes()
        .get("support@reply.acme.com"));
    request!(api, "PATCH", "/v1/inboxes/ibx_1", json!({"from_name": ""}), |c, p| c.inboxes().update("ibx_1", p));
    request!(api, "DELETE", "/v1/inboxes/ibx_1", Value::Null, |c, p| c.inboxes().delete("ibx_1"));
    request!(
        api,
        "POST",
        "/v1/inboxes/ibx_1/emails",
        json!({"to": ["jane@example.com"], "subject": "Hello", "text": "Hi"}),
        |c, p| c.inboxes().send("ibx_1", p)
    );
    request!(
        api,
        "GET",
        "/v1/inboxes/ibx_1/threads?folders=inbox%2Carchive&labels=lbl_1%2Clbl_2&read=false&q=invoice&limit=20",
        Value::Null,
        |c, p| c.inboxes().list_threads(
            "ibx_1",
            json!({"folders": "inbox,archive", "labels": "lbl_1,lbl_2", "read": false, "q": "invoice", "limit": 20})
        )
    );
    request!(api, "GET", "/v1/inboxes/ibx_1/threads/search?query=refund&read=true", Value::Null, |c, p| c
        .inboxes()
        .search_threads("ibx_1", json!({"query": "refund", "read": "true"})));
    request!(api, "GET", "/v1/inboxes/ibx_1/threads/thr_1", Value::Null, |c, p| c
        .inboxes()
        .get_thread("ibx_1", "thr_1"));
    request!(api, "PATCH", "/v1/inboxes/ibx_1/threads/thr_1", json!({"folder": "archive", "read": true}), |c, p| c
        .inboxes()
        .update_thread("ibx_1", "thr_1", p));
    request!(api, "DELETE", "/v1/inboxes/ibx_1/threads/thr_1", Value::Null, |c, p| c
        .inboxes()
        .delete_thread("ibx_1", "thr_1"));
    request!(api, "GET", "/v1/inboxes/ibx_1/threads/thr_1/emails", Value::Null, |c, p| c
        .inboxes()
        .list_thread_emails("ibx_1", "thr_1"));
    request!(api, "GET", "/v1/inboxes/ibx_1/threads/thr_1/emails/inb_1", Value::Null, |c, p| c
        .inboxes()
        .get_thread_email("ibx_1", "thr_1", "inb_1"));
    request!(
        api,
        "POST",
        "/v1/inboxes/ibx_1/threads/thr_1/emails/inb_1/reply",
        json!({"text": "Thanks", "reply_all": true}),
        |c, p| c.inboxes().reply("ibx_1", "thr_1", "inb_1", p)
    );
    request!(api, "PATCH", "/v1/inboxes/ibx_1/threads/thr_1", json!({"assignee_email": null}), |c, p| c
        .inboxes()
        .update_thread("ibx_1", "thr_1", p));
    request!(
        api,
        "POST",
        "/v1/inboxes/ibx_1/threads/thr_1/emails/inb_1/forward",
        json!({"to": "finance@acme.com", "text": "FYI"}),
        |c, p| c.inboxes().forward("ibx_1", "thr_1", "inb_1", p)
    );
    request!(
        api,
        "POST",
        "/v1/inboxes/ibx_1/drafts",
        json!({"thread_id": "thr_1", "reply_to_email_id": "inb_1", "text": "On it."}),
        |c, p| c.inboxes().create_draft("ibx_1", p)
    );
    request!(api, "GET", "/v1/inboxes/ibx_1/drafts?thread_id=thr_1&limit=10", Value::Null, |c, p| c
        .inboxes()
        .list_drafts("ibx_1", json!({"thread_id": "thr_1", "limit": 10})));
    request!(api, "GET", "/v1/inboxes/ibx_1/drafts/drf_1", Value::Null, |c, p| c.inboxes().get_draft("ibx_1", "drf_1"));
    request!(api, "PATCH", "/v1/inboxes/ibx_1/drafts/drf_1", json!({"subject": "Refund"}), |c, p| c
        .inboxes()
        .update_draft("ibx_1", "drf_1", p));
    request!(api, "DELETE", "/v1/inboxes/ibx_1/drafts/drf_1", Value::Null, |c, p| c
        .inboxes()
        .delete_draft("ibx_1", "drf_1"));
    request!(
        api,
        "POST",
        "/v1/inboxes/ibx_1/drafts/drf_1/send",
        json!({"expected_updated_at": "2026-12-23T08:00:00Z"}),
        |c, p| c.inboxes().send_draft("ibx_1", "drf_1", Some("2026-12-23T08:00:00Z"))
    );
    request!(
        api,
        "POST",
        "/v1/inboxes/ibx_1/drafts/drf_1/attachments",
        json!({"filename": "a.txt", "content": "aGk="}),
        |c, p| c.inboxes().add_draft_attachment("ibx_1", "drf_1", p)
    );
    request!(api, "DELETE", "/v1/inboxes/ibx_1/drafts/drf_1/attachments/att_1", Value::Null, |c, p| c
        .inboxes()
        .delete_draft_attachment("ibx_1", "drf_1", "att_1"));
    request!(api, "POST", "/v1/inboxes/ibx_1/drafts/drf_1/send", Value::Null, |c, p| c
        .inboxes()
        .send_draft("ibx_1", "drf_1", None));
    request!(api, "POST", "/v1/inboxes/ibx_1/threads/thr_1/labels", json!({"labels": ["lbl_1"]}), |c, p| c
        .inboxes()
        .add_thread_labels("ibx_1", "thr_1", p));
    request!(api, "PUT", "/v1/inboxes/ibx_1/threads/thr_1/labels", json!({"labels": []}), |c, p| c
        .inboxes()
        .set_thread_labels("ibx_1", "thr_1", p));
    request!(api, "DELETE", "/v1/inboxes/ibx_1/threads/thr_1/labels/lbl_1", Value::Null, |c, p| c
        .inboxes()
        .remove_thread_label("ibx_1", "thr_1", "lbl_1"));
    request!(api, "GET", "/v1/inboxes/ibx_1/labels", Value::Null, |c, p| c.inboxes().list_labels("ibx_1"));
    request!(api, "POST", "/v1/inboxes/ibx_1/labels", json!({"name": "Billing", "color": "#2563EB"}), |c, p| c
        .inboxes()
        .create_label("ibx_1", p));
    request!(api, "PATCH", "/v1/inboxes/ibx_1/labels/lbl_1", json!({"name": "Invoices"}), |c, p| c
        .inboxes()
        .update_label("ibx_1", "lbl_1", p));
    request!(api, "DELETE", "/v1/inboxes/ibx_1/labels/lbl_1", Value::Null, |c, p| c
        .inboxes()
        .delete_label("ibx_1", "lbl_1"));
    request!(
        api,
        "POST",
        "/v1/api-keys",
        json!({"name": "Billing service", "scope": "sending_access", "environment": "live", "expires_in_days": 90, "domain_id": "dom_1", "stream": "receipts"}),
        |c, p| c.api_keys().create(p)
    );
    request!(api, "GET", "/v1/api-keys?limit=10", Value::Null, |c, p| c.api_keys().list(json!({"limit": 10})));
    request!(api, "POST", "/v1/api-keys/key_1/pause", Value::Null, |c, p| c.api_keys().pause("key_1"));
    request!(api, "POST", "/v1/api-keys/key_1/resume", Value::Null, |c, p| c.api_keys().resume("key_1"));
    request!(api, "POST", "/v1/api-keys/key_1/revoke", Value::Null, |c, p| c.api_keys().revoke("key_1"));
    request!(api, "DELETE", "/v1/api-keys/key_1", Value::Null, |c, p| c.api_keys().delete("key_1"));
    request!(api, "GET", "/v1/credits", Value::Null, |c, p| c.credits().get(()));
    request!(api, "GET", "/v1/credits?tz=Asia%2FJakarta", Value::Null, |c, p| c
        .credits()
        .get(json!({"tz": "Asia/Jakarta"})));
    request!(api, "GET", "/v1/credits/ledger?limit=50&offset=50", Value::Null, |c, p| c
        .credits()
        .list_ledger(json!({"limit": 50, "offset": 50})));
    request!(api, "GET", "/v1/workspaces/usage", Value::Null, |c, p| c.workspaces().usage());
    request!(api, "GET", "/v1/workspaces/audit-log?type=account&limit=50", Value::Null, |c, p| c
        .workspaces()
        .list_audit_log(json!({"type": "account", "limit": 50})));
}

/// Every method is called in this file.
#[test]
fn every_method_is_tested() {
    let tests: String = include_str!("api.rs").split_whitespace().collect();
    let mut methods = 0;
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/resources")).unwrap() {
        let path = file.unwrap().path();
        let resource = path.file_stem().unwrap().to_str().unwrap();
        for method in std::fs::read_to_string(&path).unwrap().split("pub async fn ").skip(1) {
            let name = &method[..method.find('(').unwrap()];
            assert!(tests.contains(&format!(".{resource}().{name}(")), "{resource}().{name} is not tested");
            methods += 1;
        }
    }
    assert!(methods > 170, "{methods}");
}

#[tokio::test]
async fn send_makes_a_json_request() {
    let api = Api::answering(202, "", r#"{"id":"msg_1","status":"queued"}"#);
    let email =
        json!({ "from": "Acme <hello@acme.com>", "to": ["jane@example.com"], "subject": "Grüße 🎉", "text": "Hi" });
    let answer = api.client.emails().send(&email).await.unwrap();
    assert_eq!(answer["id"], "msg_1");
    let call = api.last();
    assert_eq!((call.verb.as_str(), call.path.as_str(), call.json()), ("POST", "/v1/emails", email));
    assert_eq!(call.header("authorization"), Some("Bearer ps_test_abc123"));
    assert_eq!(call.header("accept"), Some("application/json"));
    assert_eq!(call.header("user-agent"), Some(format!("postilon-rust/{VERSION}").as_str()));
    assert_eq!(call.header("idempotency-key"), None);
}

#[tokio::test]
async fn fields_can_be_a_type_of_your_own() {
    #[derive(serde::Serialize)]
    struct Email<'a> {
        from: &'a str,
        to: Vec<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        subject: Option<&'a str>,
    }
    let api = Api::ok();
    api.client.emails().send(Email { from: "a@acme.com", to: vec!["b@example.com"], subject: None }).await.unwrap();
    assert_eq!(api.last().json(), json!({ "from": "a@acme.com", "to": ["b@example.com"] }));
}

#[tokio::test]
async fn idempotency_keys_are_sent() {
    let api = Api::ok();
    let c = &api.client;
    let p = json!({ "text": "Hi" });
    macro_rules! key {
        ($path:literal, $call:expr) => {
            $call.await.unwrap();
            let call = api.last();
            assert_eq!(
                (call.path.as_str(), call.header("idempotency-key"), call.json()),
                ($path, Some("key-1"), p.clone())
            );
        };
    }
    key!("/v1/emails", c.emails().send_with_key(&p, "key-1"));
    key!("/v1/emails/msg_1/resend", c.emails().resend_with_key("msg_1", &p, "key-1"));
    key!("/v1/events/send", c.events().send_with_key(&p, "key-1"));
    key!("/v1/inbound/inb_1/forward", c.inbound().forward_with_key("inb_1", &p, "key-1"));
    key!("/v1/inboxes/ibx_1/emails", c.inboxes().send_with_key("ibx_1", &p, "key-1"));
    key!(
        "/v1/inboxes/ibx_1/threads/thr_1/emails/inb_1/reply",
        c.inboxes().reply_with_key("ibx_1", "thr_1", "inb_1", &p, "key-1")
    );
    key!(
        "/v1/inboxes/ibx_1/threads/thr_1/emails/inb_1/forward",
        c.inboxes().forward_with_key("ibx_1", "thr_1", "inb_1", &p, "key-1")
    );
}

#[tokio::test]
async fn send_batch_takes_a_list_and_a_validation_mode() {
    let api = Api::ok();
    let emails = json!([{ "to": "a@example.com" }, { "to": "b@example.com" }]);
    api.client.emails().send_batch_with(&emails, Some("key-1"), Some("permissive")).await.unwrap();
    let call = api.last();
    assert_eq!((call.path.as_str(), call.json()), ("/v1/emails/batch", emails));
    assert_eq!(
        (call.header("idempotency-key"), call.header("x-batch-validation")),
        (Some("key-1"), Some("permissive"))
    );
}

#[tokio::test]
async fn null_is_left_out_of_the_query() {
    let api = Api::ok();
    api.client.emails().list(json!({ "status": null, "q": "a b&c", "limit": 5 })).await.unwrap();
    assert_eq!(api.last().path, "/v1/emails?limit=5&q=a+b%26c");
    api.client.emails().list(json!({ "status": null })).await.unwrap();
    assert_eq!(api.last().path, "/v1/emails");
    assert!(matches!(api.client.emails().list("x").await, Err(Error::Invalid(_))));
    assert_eq!(api.calls(), 2);
}

#[tokio::test]
async fn ids_are_escaped_and_required() {
    let api = Api::ok();
    api.client.contacts().get("jane+x@example.com").await.unwrap();
    assert_eq!(api.last().path, "/v1/contacts/jane%2Bx%40example.com");
    api.client.streams().get("a/b?c").await.unwrap();
    assert_eq!(api.last().path, "/v1/streams/a%2Fb%3Fc");
    for id in ["", ".", ".."] {
        assert!(matches!(api.client.contacts().delete(id).await, Err(Error::Invalid(_))));
    }
    assert_eq!(api.calls(), 2);
}

#[tokio::test]
async fn text_and_bytes_come_as_they_are() {
    let api = Api::answering(200, "Content-Type: text/csv\r\n", "id,subject\r\nmsg_1,Grüße\r\n");
    let csv = "id,subject\r\nmsg_1,Grüße\r\n";
    assert_eq!(api.client.emails().export_csv(json!({ "days": 7 })).await.unwrap(), csv);
    assert_eq!(api.last().path, "/v1/emails/export.csv?days=7");
    assert_eq!(api.client.contacts().export_csv().await.unwrap(), csv);
    assert_eq!(api.last().path, "/v1/contacts/export.csv");
    assert_eq!(api.client.broadcasts().export_recipients_csv("bc_1").await.unwrap(), csv);
    assert_eq!(api.last().path, "/v1/broadcasts/bc_1/recipients/export.csv");
    assert_eq!(api.client.domains().get_zone_file("dom_1").await.unwrap(), csv);
    assert_eq!(api.last().path, "/v1/domains/dom_1/zone-file");

    let api = Api::answering(200, "", vec![0, 159, 146, 150]);
    assert_eq!(api.client.inbound().attachment("inb_1", 0).await.unwrap(), [0, 159, 146, 150]);
    assert_eq!(api.last().path, "/v1/inbound/inb_1/attachments/0");
    assert_eq!(api.client.inbound().raw("inb_1").await.unwrap(), [0, 159, 146, 150]);
    assert_eq!(api.last().path, "/v1/inbound/inb_1/raw");
}

#[tokio::test]
async fn suppressions_as_csv() {
    let api = Api::ok();
    api.client.suppressions().import_csv("jane@example.com\n", json!({ "reason": "hard_bounce" })).await.unwrap();
    let call = api.last();
    assert_eq!((call.verb.as_str(), call.path.as_str()), ("POST", "/v1/suppressions/import"));
    let body = String::from_utf8(call.body.clone()).unwrap();
    assert!(body.contains("name=\"reason\"\r\n\r\nhard_bounce\r\n"), "{body}");
    assert!(body.contains("filename=\"suppressions.csv\"\r\n"), "{body}");
    assert!(body.contains("\r\n\r\njane@example.com\n\r\n"), "{body}");

    let api = Api::answering(200, "Content-Type: text/csv\r\n", "email,reason,stream,created_at\n");
    assert_eq!(api.client.suppressions().export_csv().await.unwrap(), "email,reason,stream,created_at\n");
    assert_eq!(api.last().path, "/v1/suppressions/export.csv");
}

#[tokio::test]
async fn import_sends_the_csv_as_a_file() {
    let api = Api::ok();
    let fields = json!({ "on_conflict": "skip", "segments": [{ "id": "seg_1" }], "topics": null });
    api.client.contacts().import_csv("email\njane@example.com\n", fields).await.unwrap();
    let call = api.last();
    assert_eq!((call.verb.as_str(), call.path.as_str()), ("POST", "/v1/contacts/imports"));
    let boundary = call.header("content-type").unwrap().strip_prefix("multipart/form-data; boundary=").unwrap();
    let body = String::from_utf8(call.body.clone()).unwrap();
    let parts: Vec<_> = body.split(&format!("--{boundary}")).collect();
    assert_eq!(parts.len(), 5, "{body}");
    assert!(parts[1].contains("name=\"on_conflict\"") && parts[1].ends_with("\r\n\r\nskip\r\n"), "{body}");
    assert!(parts[2].contains("name=\"segments\"") && parts[2].ends_with("\r\n\r\n[{\"id\":\"seg_1\"}]\r\n"), "{body}");
    assert!(parts[3].contains("name=\"file\"; filename=\"contacts.csv\""), "{body}");
    assert!(
        parts[3].contains("Content-Type: text/csv") && parts[3].ends_with("\r\n\r\nemail\njane@example.com\n\r\n"),
        "{body}"
    );
}

#[test]
fn the_key_is_required_and_hidden() {
    for key in ["", " ", "ps_test_\n"] {
        assert!(matches!(Postilon::new(key), Err(Error::Invalid(_))));
    }
    let client = Postilon::new("ps_test_abc123").unwrap();
    assert!(!format!("{client:?} {:?}", client.emails()).contains("abc123"));
}

fn api_error<T: std::fmt::Debug>(result: postilon::Result<T>) -> postilon::ApiError {
    match result {
        Err(Error::Api(e)) => e,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn an_api_error_has_status_code_and_message() {
    let api = Api::answering(
        403,
        "X-RateLimit-Reset: 1761386403\r\n",
        r#"{"error":{"code":"domain_not_verified","message":"Verify acme.com first."}}"#,
    );
    let error = api.client.emails().send(json!({})).await.unwrap_err();
    assert_eq!(error.to_string(), "403 domain_not_verified: Verify acme.com first.");
    let error = api_error::<()>(Err(error));
    assert_eq!((error.status, error.code.as_str(), error.rate_limit_reset), (403, "domain_not_verified", None));
    assert_eq!(api.calls(), 1);
    // Text and bytes fail the same way.
    assert_eq!(api_error(api.client.inbound().raw("inb_1").await).code, "domain_not_verified");
}

#[tokio::test]
async fn a_rate_limit_has_its_reset() {
    let api = Api::answering(
        429,
        "X-RateLimit-Reset: 1761386403\r\n",
        r#"{"error":{"code":"rate_limit_exceeded","message":"Slow down."}}"#,
    );
    let error = api_error(api.client.emails().list(()).await);
    assert_eq!(error.rate_limit_reset, Some(UNIX_EPOCH + Duration::from_secs(1761386403)));
}

#[tokio::test]
async fn other_answers_get_http_error() {
    for (status, body, message) in [
        (502, "<html>Bad gateway</html>", "HTTP 502"),
        (500, r#"{"error":"x"}"#, "HTTP 500"),
        (404, "", "HTTP 404"),
        (302, "", "HTTP 302"),
        (200, "<html>", "The answer is not a JSON object"),
        (200, "[]", "The answer is not a JSON object"),
    ] {
        let api = Api::answering(status, "Location: /elsewhere\r\n", body);
        let error = api_error(api.client.emails().list(()).await);
        assert_eq!((error.status, error.code.as_str(), error.message.as_str()), (status, "http_error", message));
        assert_eq!(api.calls(), 1);
    }
}

#[tokio::test]
async fn network_failures_and_timeouts_are_http_errors() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let client = Postilon::with_options("ps_test_abc123", &url, Duration::from_millis(200)).unwrap();
    // Accepted by the system, never answered.
    assert!(matches!(client.emails().list(()).await, Err(Error::Http(e)) if e.is_timeout()));
    drop(listener);
    assert!(matches!(client.emails().list(()).await, Err(Error::Http(e)) if e.is_connect()));
}

#[tokio::test]
async fn calls_can_run_in_tasks() {
    let api = Api::ok();
    let client = api.client.clone();
    let task = tokio::spawn(async move { client.emails().send(json!({ "text": "Hi" })).await });
    assert!(task.await.unwrap().is_ok());
}

const SECRET: &str = "whsec_test_fixture_secret";

/// The same body and signature as in the server's tests.
#[test]
fn the_servers_signature_is_accepted() {
    let body =
        r#"{"id":"evt_2bC5dE8fG1hJ4kL7mN0p","type":"email.delivered","data":{"subject":"Grüße – 🎉"}}"#.as_bytes();
    let header = "t=1761386403,v1=7aed1efef187a50bfc3f2cc7d81ec15fe66f294727a58336826aa6878d7b96f6";
    assert!(webhook::verify_signature_within(body, header, SECRET, Duration::from_secs(36500 * 86400)));
    assert!(!webhook::verify_signature(body, header, SECRET));
}

#[test]
fn signatures_are_checked() {
    let body = br#"{"id":"evt_1"}"#;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let sign = |secret: &str, t: u64| {
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(format!("{t}.").as_bytes());
        mac.update(body);
        mac.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>()
    };
    let good = sign(SECRET, now);
    let accepts = |header: &str| webhook::verify_signature(body, header, SECRET);
    assert!(accepts(&format!("t={now},v1={good}")));
    assert!(accepts(&format!("t={now}, v1={}", good.to_uppercase())));
    assert!(
        accepts(&format!("t={now},v1={},v1={good}", sign("whsec_old", now))),
        "either secret while one is replaced"
    );
    assert!(accepts(&format!("t={},v1={}", now - 299, sign(SECRET, now - 299))));
    for header in [
        String::new(),
        format!("t={now}"),
        format!("v1={good}"),
        format!("t={now},v1="),
        format!("t={now},v1={}", &good[..62]),
        format!("t={now},v1={}", "é".repeat(32)),
        format!("t={now},v0={good}"),
        format!("t=x,v1={good}"),
        format!("t=-{now},v1={good}"),
        format!("t={},v1={good}", now - 1),
        format!("t={now},v1={}", sign("whsec_other", now)),
        format!("t={},v1={}", now - 301, sign(SECRET, now - 301)),
        format!("t={},v1={}", now + 400, sign(SECRET, now + 400)),
    ] {
        assert!(!accepts(&header), "{header}");
    }
    assert!(!webhook::verify_signature(b"{}", &format!("t={now},v1={good}"), SECRET), "another body");
    assert!(!webhook::verify_signature(body, &format!("t={now},v1={}", sign("", now)), ""), "no secret");
}

use app::models::PushVisitor;
use laravel::testing::prelude::*;
use laravel_webpush::{PushSubscription, VapidKeys};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The browser's `auth` secret: 16 bytes, unpadded base64url.
const AUTH: &str = "AAECAwQFBgcICQoLDA0ODw";

/// The application with a freshly generated VAPID key pair, as `cargo run -- webpush:vapid` writes it.
fn app_with_keys() -> Application {
    let keys = VapidKeys::generate().expect("VAPID keys");

    app::testing::configure()
        .with_envs([
            ("VAPID_PUBLIC_KEY", keys.public_key()),
            ("VAPID_PRIVATE_KEY", keys.private_key()),
            ("VAPID_SUBJECT", "mailto:demo@example.com".to_owned()),
        ])
        .create()
}

/// The public demo with keys set: it still sends nothing.
fn public_app_with_keys() -> Application {
    let keys = VapidKeys::generate().expect("VAPID keys");

    app::testing::configure()
        .with_envs([
            ("DEMO_PUBLIC", "true".to_owned()),
            ("VAPID_PUBLIC_KEY", keys.public_key()),
            ("VAPID_PRIVATE_KEY", keys.private_key()),
        ])
        .create()
}

/// A subscription as the browser's `toJSON()` makes it. The receiver key is a real P-256 point, so the payload can be
/// encrypted for it.
fn subscription(endpoint: &str) -> serde_json::Value {
    let browser = VapidKeys::generate().expect("a P-256 key pair");

    json!({ "endpoint": endpoint, "keys": { "p256dh": browser.public_key(), "auth": AUTH } })
}

/// A push service that answers every `POST` to `/push/{name}` with `status`.
async fn push_service(status: u16, names: &[&str]) -> MockServer {
    let server = MockServer::start().await;

    for name in names {
        Mock::given(method("POST"))
            .and(path(format!("/push/{name}")))
            .respond_with(ResponseTemplate::new(status))
            .mount(&server)
            .await;
    }

    server
}

async fn stored() -> laravel::Result<Vec<PushSubscription>> {
    PushSubscription::query()
        .order_by(PushSubscription::id.asc())
        .get()
        .await
}

#[laravel::test]
async fn without_keys_the_page_explains_and_disables_the_buttons(app: Application) {
    app.get("/web-push")
        .await
        .assert_ok()
        .assert_see("No VAPID keys are configured")
        .assert_see("webpush:vapid")
        .assert_see_html(r#"id="web-push-subscribe" disabled"#)
        .assert_see_html(r#"id="web-push-test" disabled"#)
        .assert_see_html(r#"id="web-push-unsubscribe" class="secondary" disabled"#);

    app.post("/web-push/subscriptions")
        .json(subscription("https://push.example.com/send/abc"))
        .await
        .assert_forbidden();
    app.post("/web-push/test").await.assert_forbidden();
}

#[laravel::test(app = app_with_keys)]
async fn with_keys_the_page_offers_the_buttons_and_the_public_key(app: Application) {
    let public_key = app
        .config()
        .section::<laravel_webpush::WebPushConfig>()
        .public_key
        .clone()
        .unwrap();

    app.get("/web-push")
        .await
        .assert_ok()
        .assert_see("VAPID keys are configured")
        .assert_see_html(&format!(r#"data-public-key="{public_key}""#))
        .assert_dont_see_html(r#"id="web-push-subscribe" disabled"#)
        .assert_dont_see("No VAPID keys are configured");
}

#[laravel::test(app = public_app_with_keys)]
async fn the_public_demo_sends_nothing_even_with_keys(app: Application) {
    app.get("/web-push")
        .await
        .assert_ok()
        .assert_see("switched off on the public demo")
        .assert_see_html(r#"id="web-push-subscribe" disabled"#);

    app.post("/web-push/subscriptions")
        .json(subscription("https://push.example.com/send/abc"))
        .await
        .assert_forbidden();
    app.post("/web-push/test").await.assert_forbidden();
}

#[laravel::test(app = app_with_keys)]
async fn subscribing_stores_a_row_for_the_visitor(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/web-push/subscriptions")
        .json(subscription("https://push.example.com/send/abc"))
        .await;

    response
        .assert_created()
        .assert_json_path("subscriptions", 1)
        .assert_json_path("message", "This browser is subscribed.");

    let rows = stored().await?;
    let visitor = PushVisitor::query().first().await?.expect("a visitor was created");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].endpoint, "https://push.example.com/send/abc");
    assert_eq!(rows[0].subscribable_id, visitor.id);
    assert_eq!(rows[0].auth_token.as_deref(), Some(AUTH));

    app.get("/web-push")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see("https://push.example.com");

    Ok(())
}

#[laravel::test(app = app_with_keys)]
async fn subscribing_the_same_endpoint_again_updates_it(app: Application) -> laravel::Result<()> {
    let first = app
        .post("/web-push/subscriptions")
        .json(subscription("https://push.example.com/send/abc"))
        .await;
    first.assert_created();

    let renewed = subscription("https://push.example.com/send/abc");
    let new_key = renewed["keys"]["p256dh"].as_str().unwrap().to_owned();

    app.post("/web-push/subscriptions")
        .with_cookies_from(&first)
        .json(renewed)
        .await
        .assert_ok()
        .assert_json_path("subscriptions", 1)
        .assert_json_path("message", "This browser was already subscribed: its keys were updated.");

    let rows = stored().await?;

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].public_key.as_deref(), Some(new_key.as_str()));
    assert_eq!(PushVisitor::query().get().await?.len(), 1);

    Ok(())
}

#[laravel::test(app = app_with_keys)]
async fn a_malformed_subscription_is_refused(app: Application) -> laravel::Result<()> {
    app.post("/web-push/subscriptions")
        .json(
            json!({ "endpoint": "https://push.example.com/send/abc", "keys": { "p256dh": "not-a-key", "auth": AUTH } }),
        )
        .await
        .assert_status(422);
    app.post("/web-push/subscriptions")
        .json(json!({ "endpoint": "ftp://push.example.com/send/abc", "keys": { "p256dh": "x", "auth": "y" } }))
        .await
        .assert_status(422);

    assert!(stored().await?.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_keys)]
async fn unsubscribing_deletes_the_row(app: Application) -> laravel::Result<()> {
    let subscribed = app
        .post("/web-push/subscriptions")
        .json(subscription("https://push.example.com/send/abc"))
        .await;
    subscribed.assert_created();

    // Another visitor cannot delete it.
    app.post("/web-push/subscriptions/delete")
        .json(json!({ "endpoint": "https://push.example.com/send/abc" }))
        .await
        .assert_ok()
        .assert_json_path("deleted", 0);
    assert_eq!(stored().await?.len(), 1);

    app.post("/web-push/subscriptions/delete")
        .with_cookies_from(&subscribed)
        .json(json!({ "endpoint": "https://push.example.com/send/abc" }))
        .await
        .assert_ok()
        .assert_json_path("deleted", 1)
        .assert_json_path("subscriptions", 0);

    assert!(stored().await?.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_keys)]
async fn a_test_notification_needs_a_subscription(app: Application) {
    app.post("/web-push/test").await.assert_status(409);
}

#[laravel::test(app = app_with_keys)]
async fn the_test_notification_is_delivered_encrypted_and_signed(app: Application) {
    let server = push_service(201, &["alive"]).await;
    let subscribed = app
        .post("/web-push/subscriptions")
        .json(subscription(&format!("{}/push/alive", server.uri())))
        .await;
    subscribed.assert_created();

    app.post("/web-push/test")
        .with_cookies_from(&subscribed)
        .await
        .assert_ok()
        .assert_json_path("sent", 1)
        .assert_json_path("removed", 0);

    let requests = server.received_requests().await.expect("recorded requests");

    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].url.path(), "/push/alive");
    assert_eq!(
        requests[0]
            .headers
            .get("content-encoding")
            .map(|value| value.to_str().unwrap()),
        Some("aes128gcm")
    );
    assert!(
        requests[0]
            .headers
            .get("authorization")
            .is_some_and(|value| value.to_str().unwrap().starts_with("vapid t="))
    );
    assert!(!requests[0].body.is_empty());
    assert!(
        !String::from_utf8_lossy(&requests[0].body).contains("OzSuite demo"),
        "the payload is encrypted"
    );
}

#[laravel::test(app = app_with_keys)]
async fn a_subscription_the_push_service_reports_gone_is_deleted(app: Application) -> laravel::Result<()> {
    let server = push_service(201, &["alive"]).await;
    Mock::given(method("POST"))
        .and(path("/push/gone"))
        .respond_with(ResponseTemplate::new(410))
        .mount(&server)
        .await;

    let alive = app
        .post("/web-push/subscriptions")
        .json(subscription(&format!("{}/push/alive", server.uri())))
        .await;
    alive.assert_created();
    app.post("/web-push/subscriptions")
        .with_cookies_from(&alive)
        .json(subscription(&format!("{}/push/gone", server.uri())))
        .await
        .assert_created()
        .assert_json_path("subscriptions", 2);

    app.post("/web-push/test")
        .with_cookies_from(&alive)
        .await
        .assert_ok()
        .assert_json_path("sent", 2)
        .assert_json_path("removed", 1)
        .assert_json_path("subscriptions", 1);

    let rows = stored().await?;

    assert_eq!(rows.len(), 1);
    assert!(rows[0].endpoint.ends_with("/push/alive"));
    assert_eq!(server.received_requests().await.expect("recorded requests").len(), 2);

    Ok(())
}

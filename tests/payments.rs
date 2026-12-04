mod support;

use laravel::testing::prelude::*;
use laravel_mollie::MollieClient;
use laravel_mollie::testing::MockMollieClient;
use laravel_paypal_rest::PayPalClient;
use laravel_paypal_rest::testing::MockPayPalClient;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn order(provider: &str) -> [(&str, &str); 4] {
    [
        ("provider", provider),
        ("amount", "84.50"),
        ("description", "OzSuite demo order"),
        ("email", "buyer@example.com"),
    ]
}

#[laravel::test]
async fn without_credentials_only_the_request_is_shown(app: Application) {
    // Any HTTP call would fail the test: the framework's client is faked with no stubs.
    let http = laravel::http::client::fake();

    app.post("/payments")
        .form(order("paytr"))
        .await
        .assert_ok()
        .assert_see("Preview only")
        .assert_see("paytr_token")
        .assert_see("\"payment_amount\": \"8450\"")
        .assert_see("\"user_ip\": \"198.51.100.7\"")
        .assert_dont_see("preview-merchant-key");

    app.post("/payments")
        .form(order("mollie"))
        .await
        .assert_ok()
        .assert_see("Preview only")
        .assert_see("\"value\": \"84.50\"")
        .assert_see("\"currency\": \"EUR\"");

    app.post("/payments")
        .form(order("paypal"))
        .await
        .assert_ok()
        .assert_see("Preview only")
        .assert_see("\"intent\": \"CAPTURE\"")
        .assert_see("\"value\": \"84.50\"");

    http.assert_nothing_sent();
}

#[laravel::test]
async fn invalid_orders_are_rejected(app: Application) {
    app.post("/payments")
        .form([
            ("provider", "bitcoin"),
            ("amount", "12,5"),
            ("description", "x"),
            ("email", "nope"),
        ])
        .await
        .assert_unprocessable()
        .assert_dont_see("Preview only");
}

#[laravel::test]
async fn paytr_sends_the_signed_form_when_configured() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/odeme/api/get-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"status": "success", "token": "tok123"})))
        .expect(1)
        .mount(&server)
        .await;

    let app = app::testing::configure()
        .with_envs([
            ("PAYTR_MERCHANT_ID", "123456"),
            ("PAYTR_MERCHANT_KEY", "test-key"),
            ("PAYTR_MERCHANT_SALT", "test-salt"),
            ("PAYTR_BASE_URL", server.uri().as_str()),
        ])
        .create();

    app.get("/payments").await.assert_ok().assert_see("paytr (live)");
    app.post("/payments")
        .form(order("paytr"))
        .await
        .assert_ok()
        .assert_see("Sent to paytr.")
        .assert_see("/odeme/guvenli/tok123");
}

fn app_with_mollie_and_paypal(mollie: MockMollieClient, paypal: MockPayPalClient) -> Application {
    app::testing::configure()
        .with_envs([
            ("MOLLIE_KEY", "test_dHar4XY7LxsDOtmnkVtjNVWXLSlXsM"),
            ("PAYPAL_SANDBOX_CLIENT_ID", "sandbox-id"),
            ("PAYPAL_SANDBOX_CLIENT_SECRET", "sandbox-secret"),
        ])
        .with_services(move |app| {
            let mollie = mollie.mock_client().expect("a mock Mollie client");
            let paypal = paypal.mock_provider().expect("a mock PayPal client");

            app.singleton(move |_| {
                let client: MollieClient = mollie.clone();
                async move { Ok(client) }
            });
            app.singleton(move |_| {
                let client: PayPalClient = paypal.clone();
                async move { Ok(client) }
            });
        })
        .create()
}

#[laravel::test]
async fn mollie_and_paypal_send_through_their_clients_when_configured() {
    let mollie = MockMollieClient::new();
    mollie.add_response(
        json!({
            "resource": "payment",
            "id": "tr_demo",
            "status": "open",
            "_links": { "checkout": { "href": "https://www.mollie.com/checkout/select-method/tr_demo", "type": "text/html" } }
        }),
        201,
    );
    let paypal = MockPayPalClient::new();
    paypal.add_response(
        json!({
            "id": "5O190127TN364715T",
            "status": "CREATED",
            "links": [{ "href": "https://www.sandbox.paypal.com/checkoutnow?token=5O190127TN364715T", "rel": "approve", "method": "GET" }]
        }),
        201,
    );

    let app = app_with_mollie_and_paypal(mollie.clone(), paypal.clone());

    app.post("/payments")
        .form(order("mollie"))
        .await
        .assert_ok()
        .assert_see("Sent to mollie.")
        .assert_see("https://www.mollie.com/checkout/select-method/tr_demo");
    mollie.assert_sent("POST", "/v2/payments");

    app.post("/payments")
        .form(order("paypal"))
        .await
        .assert_ok()
        .assert_see("Sent to paypal.")
        .assert_see("checkoutnow?token=5O190127TN364715T");
    assert_eq!(paypal.request_count(), 1);
}

mod support;

use laravel::testing::prelude::*;
use laravel_openai::{OpenAI, fake, resource};
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[laravel::test]
async fn without_credentials_only_the_requests_are_shown(app: Application) {
    let http = laravel::http::client::fake();

    app.post("/ai/prompt")
        .form([("prompt", "What is a service provider?")])
        .await
        .assert_ok()
        .assert_see("Preview only")
        .assert_see("\"model\": \"gpt-5\"")
        .assert_see("\"input\": \"What is a service provider?\"");

    app.post("/ai/geocode")
        .form([("address", "Anıtkabir, Ankara")])
        .await
        .assert_ok()
        .assert_see("Preview only")
        .assert_see("Anıtkabir, Ankara")
        .assert_see("google_maps");

    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_configured_openai_client_answers() {
    let openai = OpenAI::fake([fake::response_text("A provider registers services.")]);
    let client = openai.clone();
    let app = app::testing::configure()
        .with_env("OPENAI_API_KEY", "sk-test")
        .with_services(move |app| {
            app.singleton(move |_| {
                let client: OpenAI = client.clone();
                async move { Ok(client) }
            });
        })
        .create();

    app.post("/ai/prompt")
        .form([("prompt", "What is a service provider?")])
        .await
        .assert_ok()
        .assert_see("A provider registers services.");

    openai.assert_sent(resource::RESPONSES, |request| request.params["model"] == "gpt-5");
}

#[laravel::test]
async fn a_configured_geocoder_provider_is_asked() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/search"))
        .and(query_param("q", "Anıtkabir, Ankara"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "place_id": 1, "lat": "39.925", "lon": "32.836", "display_name": "Anıtkabir, Çankaya, Ankara",
            "address": { "city": "Ankara", "country": "Türkiye", "country_code": "tr" }
        }])))
        .expect(1)
        .mount(&server)
        .await;

    let app = app::testing::configure()
        .with_envs([
            ("GEOCODER_PROVIDERS", "nominatim"),
            ("NOMINATIM_URL", server.uri().as_str()),
            ("NOMINATIM_USER_AGENT", "OzSuiteDemoTests/1.0"),
            ("NOMINATIM_MIN_INTERVAL_MS", "0"),
            ("GEOCODER_CACHE", "false"),
        ])
        .create();

    app.post("/ai/geocode")
        .form([("address", "Anıtkabir, Ankara")])
        .await
        .assert_ok()
        .assert_see("Anıtkabir, Çankaya, Ankara (39.925, 32.836) via nominatim");
}

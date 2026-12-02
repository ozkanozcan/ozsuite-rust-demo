#![allow(dead_code)]

use laravel::http::client::{self, HttpFake};
use laravel::testing::prelude::*;
use serde_json::json;

/// The token Cloudflare's Turnstile test widget submits.
pub const TURNSTILE_TOKEN: &str = "XXXX.DUMMY.TOKEN.XXXX";

/// Cloudflare's siteverify answers `success` for every token, through the framework's HTTP fake, so tests never touch
/// the network. Call it inside a test and keep the handle alive while the test sends requests.
pub fn turnstile_passes() -> HttpFake {
    client::fake().with(
        SITEVERIFY,
        client::response()
            .json(json!({"success": true, "challenge_ts": "2026-12-02T00:00:00Z", "hostname": "localhost"})),
    )
}

/// Cloudflare's siteverify rejects every token.
pub fn turnstile_fails() -> HttpFake {
    client::fake().with(
        SITEVERIFY,
        client::response().json(json!({"success": false, "error-codes": ["invalid-input-response"]})),
    )
}

const SITEVERIFY: &str = "challenges.cloudflare.com/turnstile/v0/siteverify";

/// The test application. Captcha runs on the Turnstile test keys that the demo uses without a `.env`.
pub fn app() -> Application {
    app::testing::configure().create()
}

/// The test application with the demo posts and the seeded redirect rule.
pub fn seeded_app() -> Application {
    app::testing::configure().seed(app::seeders::database).create()
}

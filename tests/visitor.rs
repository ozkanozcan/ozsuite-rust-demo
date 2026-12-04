mod support;

use laravel::testing::prelude::*;

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1";

#[laravel::test]
async fn the_current_browser_is_detected_from_the_header(app: Application) {
    app.get("/visitor")
        .header("user-agent", IPHONE)
        .await
        .assert_ok()
        .assert_see("Mobile Safari")
        .assert_see("<code>is_mobile()</code> is true");
}

#[laravel::test]
async fn a_pasted_user_agent_is_parsed(app: Application) {
    app.get(
        "/visitor?ua=Mozilla%2F5.0%20(compatible%3B%20Googlebot%2F2.1%3B%20%2Bhttp%3A%2F%2Fwww.google.com%2Fbot.html)",
    )
    .await
    .assert_ok()
    .assert_see("Googlebot")
    .assert_see("Bot");
}

#[laravel::test]
async fn addresses_are_checked_against_cloudflare_ranges(app: Application) {
    app.get("/visitor?ip=104.16.0.1")
        .await
        .assert_ok()
        .assert_see("is in Cloudflare's ranges.");

    app.get("/visitor?ip=8.8.8.8")
        .await
        .assert_ok()
        .assert_see("is not a Cloudflare address.");

    app.get("/visitor?ip=nonsense")
        .await
        .assert_ok()
        .assert_see("is not an IP address.");
}

#[laravel::test]
async fn a_forged_cf_connecting_ip_is_not_believed(app: Application) {
    // The test client has no Cloudflare peer, so the header changes nothing.
    app.get("/visitor")
        .header("cf-connecting-ip", "203.0.113.9")
        .await
        .assert_ok()
        .assert_dont_see("<code>203.0.113.9</code>");
}

#[laravel::test]
async fn initials_avatars_render_as_svg_and_png(app: Application) {
    let svg = app.get("/visitor/avatar.svg?name=Ada%20Lovelace&size=64").await;
    svg.assert_ok().assert_header("content-type", "image/svg+xml");
    assert!(svg.text().contains(">AL<"));

    app.get("/visitor/avatar.png?name=Ada%20Lovelace")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    app.get("/visitor?name=Barış%20Manço")
        .await
        .assert_ok()
        .assert_see_html("<svg")
        .assert_see_html(r#"src="/visitor/avatar.png?name="#);
}

mod support;

use laravel::testing::prelude::*;
use laravel_purifier::Purifier;

#[laravel::test(app = support::app)]
async fn valid_values_pass_and_are_formatted(app: Application) {
    let _siteverify = support::turnstile_passes();

    app.post("/validation")
        .form([
            ("iban", "tr33 0006 1005 1978 6457 8413 26"),
            ("bic", "DEUTDEFF"),
            ("vat_number", "de 136.695.976"),
            ("id_kind", "tr_tckn"),
            ("national_id", "10000000146"),
            ("html", "<p>Hi</p>"),
            ("cf-turnstile-response", support::TURNSTILE_TOKEN),
        ])
        .await
        .assert_ok()
        .assert_see("Every value passed.")
        .assert_see("TR33 0006 1005 1978 6457 8413 26")
        .assert_see("DEUTDEFFXXX")
        .assert_see("DE136695976")
        .assert_see("100******46")
        .assert_dont_see_html(r#"value="10000000146""#);
}

#[laravel::test(app = support::app)]
async fn invalid_values_fail_with_field_errors(app: Application) {
    let _siteverify = support::turnstile_passes();

    app.post("/validation")
        .form([
            ("iban", "TR33 0006 1005 1978 6457 8413 27"),
            ("bic", "DEUT"),
            ("vat_number", "DE136695977"),
            ("id_kind", "tr_tckn"),
            ("national_id", "10000000145"),
            ("cf-turnstile-response", support::TURNSTILE_TOKEN),
        ])
        .await
        .assert_unprocessable()
        .assert_dont_see("Every value passed.")
        .assert_see("is not a valid TC Kimlik No")
        .assert_see_html(r#"id="iban" name="iban" value="TR33 0006 1005 1978 6457 8413 27""#);
}

#[laravel::test(app = support::app)]
async fn other_national_id_kinds_are_checked_too(app: Application) {
    let _siteverify = support::turnstile_passes();

    for (kind, valid, invalid) in [
        ("br_cpf", "111.444.777-35", "111.444.777-36"),
        ("es_dni", "12345678Z", "12345678A"),
    ] {
        app.post("/validation")
            .form([
                ("id_kind", kind),
                ("national_id", valid),
                ("cf-turnstile-response", support::TURNSTILE_TOKEN),
            ])
            .await
            .assert_ok();

        app.post("/validation")
            .form([
                ("id_kind", kind),
                ("national_id", invalid),
                ("cf-turnstile-response", support::TURNSTILE_TOKEN),
            ])
            .await
            .assert_unprocessable();
    }
}

#[laravel::test(app = support::app)]
async fn the_captcha_is_required(app: Application) {
    app.post("/validation")
        .form([("id_kind", "tr_tckn")])
        .await
        .assert_unprocessable()
        .assert_dont_see("Every value passed.");
}

#[laravel::test(app = support::app)]
async fn untrusted_html_is_sanitized(app: Application) {
    let _siteverify = support::turnstile_passes();

    app.post("/validation")
        .form([
            ("id_kind", "tr_tckn"),
            ("html", r#"<p onclick="steal()">Hello</p><script>alert(1)</script>"#),
            ("cf-turnstile-response", support::TURNSTILE_TOKEN),
        ])
        .await
        .assert_ok()
        .assert_dont_see_html("<script>alert(1)</script>")
        .assert_see_html("<p>Hello</p>");

    let purifier = app.resolve::<Purifier>().await;

    assert_eq!(purifier.clean("<b>ok</b><script>alert(1)</script>"), "<b>ok</b>");
}

#[laravel::test(app = support::app)]
async fn a_token_that_siteverify_rejects_fails_the_captcha_field(app: Application) {
    let siteverify = support::turnstile_fails();

    app.post("/validation")
        .form([
            ("id_kind", "tr_tckn"),
            ("national_id", "10000000146"),
            ("cf-turnstile-response", support::TURNSTILE_TOKEN),
        ])
        .await
        .assert_unprocessable()
        .assert_dont_see("Every value passed.");

    siteverify.assert_sent_count(1);
}

fn app_with_a_known_image_captcha() -> Application {
    app::testing::configure()
        .with_services(|app| {
            app.singleton(async |_| {
                Ok(laravel_captcha::image::ImageCaptcha::new().preset(
                    "flat",
                    laravel_captcha::image::Options::preset_flat().fixed_answer("k3y9"),
                ))
            });
        })
        .create()
}

#[laravel::test(app = app_with_a_known_image_captcha)]
async fn the_image_captcha_accepts_the_answer_once(app: Application) {
    app.get("/validation")
        .await
        .assert_ok()
        .assert_see_html(r#"class="captcha-image""#);

    let image = app.get("/captcha/flat").await;
    image.assert_ok().assert_header("content-type", "image/jpeg");

    app.post("/validation/image-captcha")
        .with_cookies_from(&image)
        .form([("image_captcha", "k3y9")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("The image captcha was solved.");

    // The answer was used up.
    app.post("/validation/image-captcha")
        .with_cookies_from(&image)
        .from("/validation")
        .form([("image_captcha", "k3y9")])
        .await
        .assert_redirect_back_with_errors(&["image_captcha"]);
}

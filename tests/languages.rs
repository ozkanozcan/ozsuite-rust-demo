use laravel::testing::prelude::*;

const HEADINGS: [(&str, &str, &str); 3] = [
    ("/languages", "en", "Languages"),
    ("/tr/diller", "tr", "Diller"),
    ("/de/sprachen", "de", "Sprachen"),
];

#[laravel::test]
async fn the_page_answers_in_each_language(app: Application) {
    for (path, locale, heading) in HEADINGS {
        app.get(path)
            .await
            .assert_ok()
            .assert_see_html(&format!("<section class=\"card\" lang=\"{locale}\">"))
            .assert_see_html(&format!("<h2>{heading}</h2>"))
            .assert_see_html(&format!("<p><code>{locale}</code> "));
    }

    app.get("/tr/diller")
        .await
        .assert_see("Bu sayfanın her dil için ayrı bir adresi var.");
    app.get("/de/sprachen")
        .await
        .assert_see("Diese Seite hat für jede Sprache eine eigene Adresse.");
}

#[laravel::test]
async fn the_hidden_default_prefix_redirects_to_the_plain_url(app: Application) {
    let response = app.get("/en/languages").await;
    response.assert_redirect();

    let location = response.header("location").expect("a location header").to_owned();
    assert!(
        location.ends_with("/languages") && !location.contains("/en/"),
        "{location}"
    );
}

#[laravel::test]
async fn the_selector_and_the_hreflang_links_name_every_language(app: Application) {
    let response = app.get("/tr/diller").await;
    let origin = "http://localhost";

    response.assert_ok();
    for (path, locale, _) in HEADINGS {
        response
            .assert_see_html(&format!(
                "<a href=\"{origin}{path}\" hreflang=\"{locale}\" lang=\"{locale}\""
            ))
            .assert_see_html(&format!(
                "<link rel=\"alternate\" hreflang=\"{locale}\" href=\"{origin}{path}\">"
            ));
    }
    response.assert_see_html("hreflang=\"tr\" lang=\"tr\" aria-current=\"true\"");
}

#[laravel::test]
async fn accept_language_is_negotiated_but_never_redirects(app: Application) {
    app.get("/languages")
        .header("accept-language", "de-DE,de;q=0.9,en;q=0.5")
        .await
        .assert_ok()
        .assert_see_html("<code>de-DE,de;q=0.9,en;q=0.5</code>, which negotiates to <strong>de</strong>")
        .assert_see_html("<p><code>en</code> ")
        .assert_see_html("<h2>Languages</h2>");

    app.get("/languages")
        .await
        .assert_ok()
        .assert_see("has no <code>Accept-Language</code> header");
}

#[laravel::test]
async fn other_pages_keep_their_urls(app: Application) {
    app.get("/calendar").await.assert_ok();
    app.get("/tr/calendar").await.assert_not_found();
    app.get("/de/calendar").await.assert_not_found();
    app.get("/en/calendar").await.assert_not_found();
}

/// The public demo on its custom domain, as deployed.
fn hosted_app() -> Application {
    app::testing::configure()
        .with_envs([("DEMO_PUBLIC", "true"), ("DEMO_HOSTS", "demo.example.com")])
        .create()
}

#[laravel::test(app = hosted_app)]
async fn translated_pages_are_indexable_with_their_own_canonical_url(app: Application) {
    for (path, _, _) in HEADINGS {
        let response = app.get(path).header("host", "demo.example.com").await;

        response
            .assert_ok()
            .assert_header_missing("x-robots-tag")
            .assert_see(&format!(
                "<link rel=\"canonical\" href=\"https://demo.example.com{path}\">"
            ))
            .assert_see(&format!("<meta name=\"description\" content=\"{}\">", description()))
            .assert_see("<link rel=\"alternate\" hreflang=\"tr\" href=\"https://demo.example.com/tr/diller\">")
            .assert_see("<link rel=\"alternate\" hreflang=\"de\" href=\"https://demo.example.com/de/sprachen\">")
            .assert_see("<link rel=\"alternate\" hreflang=\"en\" href=\"https://demo.example.com/languages\">");
    }
}

#[laravel::test(app = hosted_app)]
async fn other_hosts_and_unknown_translated_paths_stay_noindex(app: Application) {
    app.get("/tr/diller")
        .header("host", "demo-main-abc123.laravel.cloud")
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, follow")
        .assert_see("<link rel=\"canonical\" href=\"https://demo.example.com/tr/diller\">");

    app.get("/tr/calendar")
        .header("host", "demo.example.com")
        .await
        .assert_not_found()
        .assert_header("x-robots-tag", "noindex, follow");
}

fn description() -> &'static str {
    app::catalog::pages()
        .find(|page| page.path == "/languages")
        .map(|page| page.description)
        .expect("Languages is in the catalog")
}

mod support;

use app::demo;
use app::models::Post;
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::process;
use laravel::testing::prelude::*;
use laravel_404to301::{Redirect as RedirectRule, Redirect404Config};
use laravel_geoip::GeoipConfig;
use laravel_lighthouse::{LighthouseConfig, MakesGraphQLRequests};
use laravel_turkiye_kargo::ShipmentRecord;

/// The public demo with the seeded data.
fn public_app() -> Application {
    app::testing::configure()
        .with_envs([("DEMO_PUBLIC", "true")])
        .seed(app::seeders::database)
        .create()
}

/// The public demo as deployed: a custom domain first, then the `*.laravel.cloud` host.
fn hosted_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("DEMO_PUBLIC", "true"),
            ("DEMO_HOSTS", "demo.example.com, *.laravel.cloud"),
        ])
        .seed(app::seeders::database)
        .create()
}

/// The public demo with provider credentials set, as if someone set them by mistake: still nothing may be sent.
fn public_app_with_credentials() -> Application {
    app::testing::configure()
        .with_envs([
            ("DEMO_PUBLIC", "true"),
            ("TELEGRAM_BOT_TOKEN", "123456:test-token"),
            ("NETGSM_USERCODE", "8500000000"),
            ("NETGSM_PASSWORD", "test-password"),
            ("NETGSM_HEADER", "OZSUITE"),
            ("FCM_CREDENTIALS_JSON", r#"{"type":"service_account"}"#),
            ("MAILGUN_DOMAIN", "mg.example.com"),
            ("MAILGUN_SECRET", "key-test"),
            ("MOLLIE_KEY", "test_dHar4XY7LxsDOtmnkVtjNVWXLSlXsM"),
            ("PAYPAL_SANDBOX_CLIENT_ID", "sandbox-id"),
            ("PAYPAL_SANDBOX_CLIENT_SECRET", "sandbox-secret"),
            ("OPENAI_API_KEY", "sk-test"),
            ("GOOGLE_MAPS_API_KEY", "maps-test"),
        ])
        .create()
}

#[laravel::test(app = public_app_with_credentials)]
async fn outbound_actions_are_refused(app: Application) {
    let http = client::fake().prevent_stray_requests();
    let notifications = notification::fake();

    for channel in ["telegram", "netgsm", "fcm"] {
        app.post("/notifications")
            .form([("channel", channel), ("to", "05321234567"), ("text", "Merhaba")])
            .await
            .assert_ok()
            .assert_see("sending is disabled on the public demo")
            .assert_dont_see("Sent through");
    }

    app.post("/mail")
        .form([
            ("mailer", "mailgun"),
            ("to", "someone@example.com"),
            ("subject", "Hello"),
            ("body", "Hi"),
        ])
        .await
        .assert_ok()
        .assert_see("sending is disabled on the public demo");

    for provider in ["mollie", "paypal"] {
        app.post("/payments")
            .form([
                ("provider", provider),
                ("amount", "10.00"),
                ("description", "Demo"),
                ("email", "buyer@example.com"),
            ])
            .await
            .assert_ok()
            .assert_see("sending is disabled on the public demo");
    }

    app.post("/ai/prompt")
        .form([("prompt", "Hello")])
        .await
        .assert_ok()
        .assert_see("sending is disabled on the public demo");

    app.post("/ai/geocode")
        .form([("address", "Moda Cad. 1, Istanbul")])
        .await
        .assert_ok()
        .assert_see("sending is disabled on the public demo");

    // VIES and Cloudflare's siteverify are skipped: a ticked box changes nothing and the widget token is enough.
    app.post("/validation")
        .form([
            ("vat_number", "DE136695976"),
            ("vies", "1"),
            ("id_kind", "tr_tckn"),
            ("cf-turnstile-response", support::TURNSTILE_TOKEN),
        ])
        .await
        .assert_ok()
        .assert_see("Every value passed.")
        .assert_see("(check digit valid, offline)");

    http.assert_nothing_sent();
    notifications.assert_nothing_sent();
}

#[laravel::test(app = public_app)]
async fn the_captcha_still_needs_the_widget_token(app: Application) {
    app.post("/validation")
        .form([("id_kind", "tr_tckn")])
        .await
        .assert_unprocessable()
        .assert_see("Complete the captcha first.");
}

#[laravel::test(app = public_app)]
async fn the_database_is_rebuilt_by_a_tick(app: Application) -> laravel::Result<()> {
    let processes = process::fake();

    app.tick(demo::RESET_TICK).await?;

    processes
        .assert_ran_where(|process| process.arguments() == ["migrate:fresh", "--seed", "--force"])
        .assert_ran_where(|process| process.arguments() == ["turkiye:seed"]);

    Ok(())
}

#[laravel::test(app = public_app)]
async fn every_response_carries_security_headers(app: Application) {
    for path in ["/", "/codes", "/this-page-does-not-exist", "/css/app.css"] {
        app.get(path)
            .await
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("x-frame-options", "DENY")
            .assert_header("referrer-policy", "strict-origin-when-cross-origin")
            .assert_header_contains("content-security-policy", "frame-ancestors 'none'")
            .assert_header_contains(
                "content-security-policy",
                "script-src 'self' https://challenges.cloudflare.com",
            );
    }

    let csp = demo::CONTENT_SECURITY_POLICY;
    assert!(!csp.contains("unsafe-eval"));

    app.get("/").await.assert_ok().assert_see(demo::BANNER);
}

/// The paths of the home page and of every page in the navigation.
fn indexable_paths() -> Vec<&'static str> {
    std::iter::once("/")
        .chain(app::catalog::pages().map(|page| page.path))
        .collect()
}

#[laravel::test(app = hosted_app)]
async fn indexable_pages_on_the_canonical_host_may_be_indexed(app: Application) {
    for path in indexable_paths() {
        let response = app.get(path).header("host", "demo.example.com").await;
        response
            .assert_ok()
            .assert_header_missing("x-robots-tag")
            .assert_see(&format!(
                "<link rel=\"canonical\" href=\"https://demo.example.com{path}\">"
            ));
    }
}

#[laravel::test(app = hosted_app)]
async fn the_head_carries_open_graph_and_twitter_tags(app: Application) {
    app.get("/codes?utm=1")
        .header("host", "demo.example.com")
        .await
        .assert_ok()
        .assert_see("<link rel=\"canonical\" href=\"https://demo.example.com/codes\">")
        .assert_see("<title>QR codes and barcodes · OzSuite for Laravel Rust</title>")
        .assert_see("<meta property=\"og:type\" content=\"website\">")
        .assert_see("<meta property=\"og:site_name\" content=\"OzSuite for Laravel Rust\">")
        .assert_see("<meta property=\"og:title\" content=\"QR codes and barcodes · OzSuite for Laravel Rust\">")
        .assert_see("<meta property=\"og:url\" content=\"https://demo.example.com/codes\">")
        .assert_see("<meta property=\"og:image\" content=\"https://demo.example.com/img/og.jpg?v=3\">")
        .assert_see("<meta property=\"og:image:width\" content=\"1200\">")
        .assert_see("<meta property=\"og:image:height\" content=\"630\">")
        .assert_see("<meta property=\"og:image:alt\"")
        .assert_see("<meta name=\"twitter:card\" content=\"summary_large_image\">")
        .assert_see("<meta name=\"twitter:image\" content=\"https://demo.example.com/img/og.jpg?v=3\">")
        .assert_dont_see("application/ld+json\">{\"@context\":\"https://schema.org\",\"@graph\"");
}

#[laravel::test(app = hosted_app)]
async fn the_home_page_has_its_title_and_structured_data(app: Application) {
    let packages = app::catalog::PACKAGES.len();

    app.get("/")
        .header("host", "demo.example.com")
        .await
        .assert_ok()
        .assert_see(&format!(
            "<title>OzSuite for Laravel Rust: {packages} packages in one live demo</title>"
        ))
        .assert_see("\"@type\":\"WebSite\"")
        .assert_see("\"@type\":\"Person\"")
        .assert_see("\"name\":\"Özkan Özcan\"")
        .assert_see("\"sameAs\":[\"https://github.com/ozkanozcan\"]")
        .assert_see("\"@type\":\"SoftwareSourceCode\"")
        .assert_see("\"codeRepository\":\"https://github.com/ozkanozcan/ozsuite-rust-demo\"")
        .assert_see("\"@type\":\"BreadcrumbList\"");
}

#[laravel::test(app = hosted_app)]
async fn other_hosts_and_other_paths_are_noindex(app: Application) {
    // The same page on the `*.laravel.cloud` host.
    app.get("/codes")
        .header("host", "demo-main-abc123.laravel.cloud")
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, follow")
        .assert_see("<link rel=\"canonical\" href=\"https://demo.example.com/codes\">");

    // Pages that are not in the navigation, images, API endpoints and error pages, on the canonical host.
    for path in [
        "/posts/create",
        "/posts/export.xlsx",
        "/posts/export.csv",
        "/codes/qr.svg",
        "/api/health",
        "/this-page-does-not-exist",
        "/css/app.css",
        "/robots.txt",
        "/llms.txt",
    ] {
        app.get(path)
            .header("host", "demo.example.com")
            .await
            .assert_header("x-robots-tag", "noindex, follow");
    }

    // A form result is not an indexable page either.
    app.post("/address")
        .header("host", "demo.example.com")
        .form([("street", "x")])
        .await
        .assert_header("x-robots-tag", "noindex, follow");
}

#[laravel::test(app = hosted_app)]
async fn robots_txt_allows_the_canonical_host_only(app: Application) {
    app.get("/robots.txt")
        .header("host", "demo.example.com")
        .await
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8")
        .assert_see("User-agent: *\nAllow: /\nDisallow: /graphql$\nDisallow: /graphql?\n")
        .assert_see("Sitemap: https://demo.example.com/sitemap.xml");

    app.get("/robots.txt")
        .header("host", "demo-main-abc123.laravel.cloud")
        .await
        .assert_ok()
        .assert_see("User-agent: *\nDisallow: /\n")
        .assert_dont_see("Allow: /")
        .assert_dont_see("Sitemap:");
}

#[laravel::test(app = hosted_app)]
async fn the_sitemap_lists_every_indexable_page(app: Application) {
    let response = app.get("/sitemap.xml").header("host", "demo.example.com").await;

    response
        .assert_ok()
        .assert_header("content-type", "application/xml")
        .assert_see("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")
        .assert_see("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">");

    let paths = indexable_paths();
    for path in &paths {
        response.assert_see(&format!("<loc>https://demo.example.com{path}</loc>"));
    }
    assert_eq!(response.text().matches("<loc>").count(), paths.len());
    assert_eq!(response.text().matches("<lastmod>").count(), paths.len());
    assert!(!response.text().contains("laravel.cloud"));
}

#[laravel::test(app = hosted_app)]
async fn llms_txt_lists_the_pages_and_the_source(app: Application) {
    let response = app.get("/llms.txt").header("host", "demo.example.com").await;

    response
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8")
        .assert_see("# OzSuite for Laravel Rust\n\n> ")
        .assert_see("\n## Pages\n")
        .assert_see("- [Home](https://demo.example.com/): ")
        .assert_see("\n## Source\n")
        .assert_see("https://github.com/ozkanozcan/ozsuite-rust-demo")
        .assert_see("https://ozkanozcan.com");

    for page in app::catalog::pages() {
        response.assert_see(&format!(
            "- [{}](https://demo.example.com{}): {}\n",
            page.title, page.path, page.description
        ));
    }
}

#[test]
fn the_page_descriptions_are_unique_and_the_right_length() {
    let mut seen = std::collections::HashSet::new();
    let home = app::seo::home_description();

    for description in app::catalog::pages()
        .map(|page| page.description)
        .chain([home.as_str()])
    {
        let length = description.chars().count();
        assert!((110..=155).contains(&length), "{length} characters: {description}");
        assert!(seen.insert(description), "duplicate description: {description}");
        assert!(!description.contains('\u{2014}'));
    }
}

#[laravel::test(app = hosted_app)]
async fn every_indexable_page_has_its_own_description(app: Application) {
    for page in app::catalog::pages() {
        app.get(page.path)
            .header("host", "demo.example.com")
            .await
            .assert_ok()
            .assert_see(&format!("<meta name=\"description\" content=\"{}\">", page.description));
    }
}

#[laravel::test(app = public_app)]
async fn without_demo_hosts_the_canonical_base_is_app_url(app: Application) {
    // `APP_URL` is the canonical base, and the test client sends its host.
    app.get("/codes")
        .await
        .assert_ok()
        .assert_header_missing("x-robots-tag")
        .assert_see("<link rel=\"canonical\" href=\"");
}

#[laravel::test(app = hosted_app)]
async fn the_seo_files_are_rate_limited(app: Application) {
    app.freeze_time();

    for _ in 0..demo::PAGES_PER_MINUTE {
        app.get("/sitemap.xml")
            .header("host", "demo.example.com")
            .await
            .assert_ok();
    }
    app.get("/robots.txt")
        .header("host", "demo.example.com")
        .await
        .assert_status(429);
}

#[laravel::test(app = public_app)]
async fn state_changing_requests_are_rate_limited(app: Application) {
    app.freeze_time();

    for _ in 0..demo::WRITES_PER_MINUTE {
        app.post("/access/two-factor/verify")
            .form([("code", "123456")])
            .await
            .assert_ok();
    }

    app.post("/access/two-factor/verify")
        .form([("code", "123456")])
        .await
        .assert_status(429);

    // Another visitor has a counter of their own.
    app.post("/access/two-factor/verify")
        .with_ip([203, 0, 113, 7])
        .form([("code", "123456")])
        .await
        .assert_ok();
}

#[laravel::test(app = public_app)]
async fn rendered_images_are_rate_limited(app: Application) {
    app.freeze_time();

    for _ in 0..demo::RENDERS_PER_MINUTE {
        app.get("/codes/qr.svg?text=hello").await.assert_ok();
    }

    app.get("/visitor/avatar.png").await.assert_status(429);
}

#[laravel::test(app = public_app)]
async fn long_query_strings_and_large_graphql_bodies_are_refused(app: Application) {
    let text = "a".repeat(demo::MAX_QUERY_BYTES + 1);
    app.get(format!("/codes/qr.svg?text={text}")).await.assert_status(414);

    let query = format!("{{ postCount }} # {}", "x".repeat(20_000));
    app.post("/graphql")
        .header("content-type", "application/json")
        .body(serde_json::json!({ "query": query }).to_string())
        .await
        .assert_status(413);
}

#[laravel::test(app = public_app)]
async fn graphql_queries_are_limited(app: Application) {
    let config = laravel::config();
    let lighthouse = config.section::<LighthouseConfig>();
    assert_eq!(lighthouse.max_query_depth, demo::GRAPHQL_MAX_DEPTH);
    assert_eq!(lighthouse.max_query_complexity, demo::GRAPHQL_MAX_COMPLEXITY);

    for example in app::http::handlers::graphql_demo::EXAMPLES {
        let response = app.graphql(example.query).await;
        assert!(!response.text().contains("\"errors\""), "{}", response.text());
    }

    let deep = app
        .graphql("{ users { posts { author { posts { author { posts { author { name } } } } } } } }")
        .await;
    assert!(deep.text().contains("\"errors\""), "{}", deep.text());
}

#[laravel::test(app = public_app)]
async fn visitor_posts_are_capped(app: Application) -> laravel::Result<()> {
    for index in 0..demo::MAX_VISITOR_POSTS {
        create!(Post {
            title: format!("Visitor post {index}"),
            body: "<p>x</p>"
        })
        .await?;
    }

    app.post("/posts")
        .form([("title", "The newest visitor post"), ("body", "<p>Hi</p>")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see_html(r#"<div class="alert alert-success" role="alert">Post published.</div>"#)
        .assert_see_html(
            r#"<div class="alert alert-info" role="alert">The public demo keeps the newest 50 visitor posts"#,
        );

    let visitor_posts = Post::query().filter(Post::user_id.is_null()).get().await?;
    assert_eq!(visitor_posts.len() as u64, demo::MAX_VISITOR_POSTS);
    assert!(visitor_posts.iter().any(|post| post.title == "The newest visitor post"));
    assert!(!visitor_posts.iter().any(|post| post.title == "Visitor post 0"));

    // The seeded posts, which have an author, are kept.
    assert_eq!(
        Post::query().filter(Post::user_id.is_not_null()).count().await?,
        3 + app::seeders::GENERATED_POSTS as u64
    );

    Ok(())
}

#[laravel::test(app = public_app)]
async fn demo_shipments_are_capped(app: Application) -> laravel::Result<()> {
    for _ in 0..demo::MAX_SHIPMENTS {
        app.post("/shipping")
            .with_ip([203, 0, 113, 9])
            .form([("carrier", "aras"), ("recipient", "Ada")])
            .await
            .assert_redirect();
        app.travel(10.seconds());
    }

    app.post("/shipping")
        .form([("carrier", "yurtici"), ("recipient", "Barış")])
        .await
        .assert_redirect();

    let shipments = ShipmentRecord::query().get().await?;
    assert_eq!(shipments.len() as u64, demo::MAX_SHIPMENTS);
    assert!(shipments.iter().any(|shipment| shipment.carrier == "yurtici"));

    Ok(())
}

#[laravel::test(app = public_app)]
async fn recorded_missing_urls_are_capped_and_geoip_stays_local(_app: Application) {
    let config = laravel::config();

    assert_eq!(
        config.section::<Redirect404Config>().max_missing_urls,
        demo::MAX_MISSING_URLS
    );

    let geoip = config.section::<GeoipConfig>();
    assert_eq!(geoip.driver, "maxmind_database");
    assert!(geoip.fallback.is_empty());
}

#[laravel::test(app = public_app)]
async fn redirects_may_not_leave_the_site(app: Application) -> laravel::Result<()> {
    create!(RedirectRule {
        from_url: "/leave",
        to_url: "https://example.com/phishing",
        redirect_code: 302_u16,
    })
    .await?;
    create!(RedirectRule {
        from_url: "/sneaky",
        to_url: "//example.com/",
        redirect_code: 302_u16,
    })
    .await?;

    app.get("/leave").await.assert_status(403);
    app.get("/sneaky").await.assert_status(403);
    app.get("/old-post").await.assert_status(301);

    Ok(())
}

#[test]
fn redirect_targets_must_be_relative_paths_on_this_site() {
    for target in ["/posts/abc", "/old-post?x=1#top", "/"] {
        assert!(demo::is_local_target(target), "{target}");
    }
    for target in [
        "https://example.com/",
        "//example.com",
        "/\\example.com",
        "\\\\example.com",
        "javascript:alert(1)",
        "example.com",
        "/x\n",
    ] {
        assert!(!demo::is_local_target(target), "{target}");
    }

    let origin = "https://rustdemo.ozkanozcan.com";
    assert!(demo::stays_on_site(
        origin,
        "https://rustdemo.ozkanozcan.com/validation"
    ));
    assert!(!demo::stays_on_site(
        origin,
        "https://rustdemo.ozkanozcan.com.evil.example/"
    ));
}

#[laravel::test]
async fn local_mode_is_unchanged(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_header_missing("x-robots-tag")
        .assert_header_missing("content-security-policy")
        .assert_dont_see(demo::BANNER);

    for path in ["/robots.txt", "/sitemap.xml", "/llms.txt"] {
        app.get(path).await.assert_not_found();
    }
}

#[test]
fn the_allowed_hosts_are_app_urls_and_demo_hosts() {
    let extra = [
        "rustdemo.ozkanozcan.com".to_owned(),
        " *.laravel.cloud ".to_owned(),
        String::new(),
    ];

    assert_eq!(
        demo::allowed_hosts("https://ozsuite-rust-demo-main-abc123.laravel.cloud", &extra),
        [
            "ozsuite-rust-demo-main-abc123.laravel.cloud",
            "*.ozsuite-rust-demo-main-abc123.laravel.cloud",
            "rustdemo.ozkanozcan.com",
            "*.laravel.cloud",
        ]
    );
    assert_eq!(
        demo::allowed_hosts("http://127.0.0.1:8000/", &[]),
        ["127.0.0.1", "*.127.0.0.1"]
    );
}

/// The public demo with a Cloudflare Web Analytics token.
fn analytics_app() -> Application {
    app::testing::configure()
        .with_envs([("DEMO_PUBLIC", "true"), ("DEMO_ANALYTICS_TOKEN", "abc123token")])
        .create()
}

#[laravel::test(app = analytics_app)]
async fn analytics_loads_when_the_token_is_set(app: Application) {
    let response = app.get("/").await;
    response.assert_ok().assert_see_html(
            "<script defer src=\"https://static.cloudflareinsights.com/beacon.min.js\" data-cf-beacon='{\"token\": \"abc123token\"}'></script>",
        );

    let policy = response.header("content-security-policy").unwrap_or_default();
    assert!(
        policy.contains("script-src 'self' https://challenges.cloudflare.com https://static.cloudflareinsights.com;")
    );
    assert!(policy.contains("connect-src 'self' https://cloudflareinsights.com;"));
}

#[laravel::test(app = public_app)]
async fn analytics_is_absent_without_a_token(app: Application) {
    let response = app.get("/").await;
    response.assert_ok();

    assert!(!response.text().contains("cloudflareinsights"));
    let policy = response.header("content-security-policy").unwrap_or_default();
    assert!(!policy.contains("cloudflareinsights"));
    assert_eq!(policy, demo::CONTENT_SECURITY_POLICY);
}

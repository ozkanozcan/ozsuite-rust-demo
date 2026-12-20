mod support;

use laravel::testing::prelude::*;

#[laravel::test(app = support::seeded_app)]
async fn every_page_renders(app: Application) {
    app.command("turkiye:seed").await.assert_successful();

    for path in [
        "/",
        "/address",
        "/validation",
        "/codes",
        "/calendar",
        "/languages",
        "/posts",
        "/posts/create",
        "/where-am-i",
        "/notifications",
        "/admin/redirects",
        "/insights",
        "/access",
        "/visitor",
        "/payments",
        "/shipping",
        "/web-push",
        "/ai",
        "/graphql-demo",
        "/developer",
    ] {
        let response = app.get(path).await;

        assert_eq!(
            response.status(),
            200,
            "{path} answered {}: {}",
            response.status(),
            response.text().chars().take(2000).collect::<String>()
        );
    }
}

#[laravel::test]
async fn the_home_page_lists_every_package(app: Application) {
    let response = app.get("/").await;

    response
        .assert_ok()
        .assert_see("OzSuite packages are community packages, not official Laravel packages.");

    for package in app::catalog::PACKAGES {
        response
            .assert_see(package.name)
            .assert_see_html(&format!("https://crates.io/crates/{}", package.name));
    }

    assert_eq!(app::catalog::PACKAGES.len(), 47);

    response.assert_see("registers 47 of the 52 OzSuite packages");
    for name in app::catalog::PACKAGES_WITHOUT_DEMO {
        response.assert_see_html(&format!("https://crates.io/crates/{name}"));
    }
}

/// The application with `DEMO_CTA=true`.
fn cta_app() -> Application {
    app::testing::configure().with_env("DEMO_CTA", "true").create()
}

#[laravel::test(app = cta_app)]
async fn the_call_to_action_shows_when_it_is_switched_on(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Hire me")
        .assert_see("Hire the developer behind these packages")
        .assert_see_html("utm_campaign=cta#contact\" rel=\"noopener\">Start a project</a>");
}

#[laravel::test]
async fn the_call_to_action_is_hidden_by_default(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_dont_see("Hire me")
        .assert_dont_see("Hire the developer behind these packages")
        .assert_see_html("https://ozkanozcan.com/#contact");
}

#[laravel::test]
async fn pages_carry_breadcrumbs_and_json_ld(app: Application) {
    app.get("/codes")
        .await
        .assert_ok()
        .assert_see_html(r#"<ol class="breadcrumb">"#)
        .assert_see_html(r#""@type":"BreadcrumbList""#)
        .assert_see("QR codes and barcodes");
}

#[test]
fn every_catalog_package_is_a_dependency_and_registered() {
    let manifest = include_str!("../Cargo.toml");
    let app_rs = include_str!("../src/app.rs");
    let dependencies: Vec<&str> = manifest
        .lines()
        .filter_map(|line| line.split_once(" = "))
        .map(|(name, _)| name.trim())
        .filter(|name| name.starts_with("laravel-") && *name != "laravel-rust")
        .collect();

    assert_eq!(dependencies.len(), app::catalog::PACKAGES.len());

    for package in app::catalog::PACKAGES {
        assert!(
            dependencies.contains(&package.name),
            "{} is not a dependency",
            package.name
        );

        // laravel-trend has no service provider: it has no config, migration or command to register.
        if package.name != "laravel-trend" {
            let module = package.name.replace('-', "_");
            assert!(
                app_rs.contains(&format!("{module}::")),
                "{} is not registered",
                package.name
            );
        }
    }
}

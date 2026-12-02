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
        "/posts",
        "/posts/create",
        "/where-am-i",
        "/notifications",
        "/admin/redirects",
    ] {
        let response = app.get(path).await;

        assert_eq!(response.status(), 200, "{path} answered {}", response.status());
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

    assert_eq!(app::catalog::PACKAGES.len(), 26);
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

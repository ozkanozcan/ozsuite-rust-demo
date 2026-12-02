use laravel::testing::prelude::*;
use laravel_geoip::GeoIp;

#[laravel::test]
async fn a_test_address_resolves_from_the_vendored_database(app: Application) {
    app.get("/where-am-i?ip=81.2.69.142")
        .await
        .assert_ok()
        .assert_see("London")
        .assert_see("United Kingdom");

    let location = app
        .resolve::<GeoIp>()
        .await
        .locate("89.160.20.112")
        .await
        .expect("a known test address");

    assert_eq!(location.iso_code.as_deref(), Some("SE"));
}

#[laravel::test]
async fn a_local_visitor_gets_the_default_location(app: Application) {
    app.get("/where-am-i")
        .await
        .assert_ok()
        .assert_see("configured default location");
}

#[laravel::test]
async fn a_malformed_address_is_reported(app: Application) {
    app.get("/where-am-i?ip=not-an-ip")
        .await
        .assert_ok()
        .assert_see_html(r#"class="alert alert-warn""#);
}

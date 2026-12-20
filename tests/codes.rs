use laravel::testing::prelude::*;

#[laravel::test]
async fn the_qr_code_is_an_svg(app: Application) {
    let response = app.get("/codes/qr.svg?text=hello").await;

    response.assert_ok().assert_header("content-type", "image/svg+xml");
    assert!(response.text().contains("<svg"));
}

#[laravel::test]
async fn the_qr_code_downloads_as_png(app: Application) {
    let response = app.get("/codes/qr.png?text=hello").await;

    response
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_download("qrcode.png");
}

#[laravel::test]
async fn barcodes_follow_the_chosen_symbology(app: Application) {
    let response = app.get("/codes/barcode.svg?type=EAN13&code=4006381333931").await;

    response.assert_ok().assert_header("content-type", "image/svg+xml");
    assert!(response.text().contains("<svg"));

    app.get("/codes/barcode.png?type=C128&code=OZSUITE-42")
        .await
        .assert_ok()
        .assert_download("barcode.png");

    app.get("/codes/barcode.svg?type=EAN13&code=4006381333932")
        .await
        .assert_unprocessable();
    app.get("/codes/barcode.svg?type=nope&code=1")
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn the_codes_page_reports_invalid_barcodes(app: Application) {
    app.get("/codes?type=EAN13&code=4006381333932")
        .await
        .assert_ok()
        .assert_see_html(r#"class="alert alert-error""#);
}

#[laravel::test]
async fn every_uuid_version_generates_a_uuid_of_that_version(app: Application) {
    for version in [1, 3, 4, 5, 6, 7, 8] {
        let response = app.get(format!("/codes?uuid_version={version}")).await;
        response.assert_ok();

        let text = response.text();
        let uuid = text
            .split_once("<code id=\"generated-uuid\">")
            .and_then(|(_, rest)| rest.split_once("</code>"))
            .map(|(uuid, _)| uuid)
            .unwrap_or_else(|| panic!("no UUID on the page for version {version}"));

        assert_eq!(uuid.len(), 36, "{uuid}");
        assert_eq!(
            uuid.as_bytes()[14],
            b'0' + version,
            "{uuid} is not a version {version} UUID"
        );
    }
}

#[laravel::test]
async fn a_version_5_uuid_hashes_the_name_in_its_namespace(app: Application) {
    app.get("/codes?uuid_version=5&uuid_name=example.com&uuid_namespace=DNS")
        .await
        .assert_ok()
        .assert_see("cfbff0d1-9375-5685-968c-48ce8b15ae17");
}

#[laravel::test]
async fn name_based_versions_need_a_name_in_a_known_namespace(app: Application) {
    // An unknown namespace falls back to DNS, an empty name to the default one.
    app.get("/codes?uuid_version=3&uuid_name=&uuid_namespace=nope")
        .await
        .assert_ok()
        .assert_see("9073926b-929f-31c2-abc9-fad77ae3e8eb");

    app.get("/codes?uuid_version=2")
        .await
        .assert_ok()
        .assert_see("The version must be 1, 3, 4, 5, 6, 7 or 8.");
}

#[laravel::test]
async fn inspecting_a_version_7_uuid_shows_its_version_and_time(app: Application) {
    let response = app.get("/codes?inspect=017F22E2-79B0-7CC3-98C4-DC0C0C07398F").await;

    response
        .assert_ok()
        .assert_see_html("<th>Version</th><td>7</td>")
        .assert_see_html("<th>Variant</th><td>1 (RFC 9562)</td>")
        .assert_see("2022-02-22T19:22:22")
        .assert_see("017f22e279b07cc398c4dc0c0c07398f")
        .assert_see("urn:uuid:017f22e2-79b0-7cc3-98c4-dc0c0c07398f");
}

#[laravel::test]
async fn inspecting_a_version_4_uuid_has_no_time(app: Application) {
    app.get("/codes?inspect=urn:uuid:f47ac10b-58cc-4372-a567-0e02b2c3d479")
        .await
        .assert_ok()
        .assert_see_html("<th>Version</th><td>4</td>")
        .assert_see("only versions 1, 6 and 7 carry one");
}

#[laravel::test]
async fn inspecting_text_that_is_not_a_uuid_shows_a_message(app: Application) {
    app.get("/codes?inspect=not-a-uuid")
        .await
        .assert_ok()
        .assert_see_html(r#"class="alert alert-error""#)
        .assert_see("is not a UUID");
}

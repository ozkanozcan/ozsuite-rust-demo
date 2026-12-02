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

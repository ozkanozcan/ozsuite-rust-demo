mod support;

use laravel::testing::prelude::*;
use laravel_turkiye_kargo::{ShipmentEventRecord, ShipmentRecord, ShipmentStatus};

#[laravel::test]
async fn carriers_links_and_detection_are_listed(app: Application) {
    app.get("/shipping?number=1Z999AA10123456784")
        .await
        .assert_ok()
        .assert_see("Yurtiçi Kargo")
        .assert_see("Trendyol Express")
        .assert_see("UPS")
        .assert_see_html("https://www.ups.com/track?loc=tr_TR&amp;tracknum=1Z999AA10123456784");
}

#[laravel::test]
async fn tracking_numbers_are_validated_by_the_rule(app: Application) {
    app.post("/shipping/check")
        .form([("number", "1234567890"), ("carrier", "")])
        .await
        .assert_ok()
        .assert_see("passes the");

    app.post("/shipping/check")
        .from("/shipping")
        .form([("number", "x"), ("carrier", "")])
        .await
        .assert_redirect_back_with_errors(&["number"]);
}

#[laravel::test]
async fn a_demo_shipment_is_created_and_tracked_to_delivery(app: Application) -> laravel::Result<()> {
    app.post("/shipping")
        .form([("carrier", "yurtici"), ("recipient", "Ayşe Yılmaz")])
        .await
        .assert_redirect();

    let shipment = ShipmentRecord::query().first().await?.expect("the shipment");
    assert_eq!(shipment.status_kind(), ShipmentStatus::Created);
    assert_eq!(shipment.tracking_number.as_deref(), Some("OZ0000000001"));

    for _ in 0..6 {
        app.post(format!("/shipping/{}/advance", shipment.id))
            .await
            .assert_redirect();
    }

    let shipment = ShipmentRecord::find(shipment.id).await?.unwrap();
    assert_eq!(shipment.status_kind(), ShipmentStatus::Delivered);
    assert_eq!(ShipmentEventRecord::query().count().await?, 6);

    app.get("/shipping")
        .await
        .assert_ok()
        .assert_see("OZ0000000001")
        .assert_see("Teslim edildi");

    Ok(())
}

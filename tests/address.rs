mod support;

use laravel::testing::prelude::*;

#[laravel::test]
async fn world_routes_feed_the_dependent_dropdowns(app: Application) {
    app.get("/world/countries/TR/states")
        .await
        .assert_ok()
        .assert_see("Ankara");
    app.get("/world/countries/DE/states")
        .await
        .assert_ok()
        .assert_see("Bavaria");
    app.get("/world/countries/XX/states").await.assert_not_found();
}

#[laravel::test]
async fn turkish_provinces_and_districts_come_from_the_seeded_tables(app: Application) {
    app.command("turkiye:seed").await.assert_successful();

    app.get("/address/provinces").await.assert_ok().assert_see("İstanbul");
    app.get("/address/provinces/6/districts")
        .await
        .assert_ok()
        .assert_see("Çankaya");
    app.get("/address/provinces/99/districts").await.assert_not_found();
}

#[laravel::test]
async fn a_turkish_address_passes(app: Application) {
    app.command("turkiye:seed").await.assert_successful();

    app.post("/address")
        .form([
            ("country", "TR"),
            ("province", "34"),
            ("district", "Kadıköy"),
            ("postal_code", "34710"),
        ])
        .await
        .assert_ok()
        .assert_see("The address is valid.")
        .assert_see("Kadıköy");
}

#[laravel::test]
async fn a_turkish_postal_code_must_match_the_province(app: Application) {
    app.post("/address")
        .from("/address")
        .form([
            ("country", "TR"),
            ("province", "34"),
            ("district", "Kadıköy"),
            ("postal_code", "06420"),
        ])
        .await
        .assert_redirect_back_with_errors(&["postal_code"]);
}

#[laravel::test]
async fn a_district_must_belong_to_the_province(app: Application) {
    app.post("/address")
        .from("/address")
        .form([
            ("country", "TR"),
            ("province", "6"),
            ("district", "Kadıköy"),
            ("postal_code", "06420"),
        ])
        .await
        .assert_redirect_back_with_errors(&["district"]);
}

#[laravel::test]
async fn postal_codes_follow_the_chosen_country(app: Application) {
    app.post("/address")
        .form([("country", "GB"), ("postal_code", "sw1a1aa")])
        .await
        .assert_ok()
        .assert_see("SW1A 1AA");

    app.post("/address")
        .from("/address")
        .form([("country", "DE"), ("postal_code", "1011")])
        .await
        .assert_redirect_back_with_errors(&["postal_code"]);
}

use laravel::testing::prelude::*;

#[laravel::test]
async fn turkish_holidays_of_2026_include_ramazan_bayrami(app: Application) {
    app.get("/calendar?country=TR&year=2026")
        .await
        .assert_ok()
        .assert_see("2026-03-20")
        .assert_see("Ramazan Bayramı")
        .assert_see("2026-10-29");
}

#[laravel::test]
async fn turkiye_is_the_default_country(app: Application) {
    app.get("/calendar?year=2026")
        .await
        .assert_ok()
        .assert_see("Cumhuriyet Bayramı");
}

#[laravel::test]
async fn business_days_skip_weekends_and_holidays(app: Application) {
    // Friday 2026-10-23 plus 5 business days skips two weekends and 29 October; the 28th is a half day and counts...
    app.get("/calendar?country=TR&year=2026&from=2026-10-23&days=5")
        .await
        .assert_ok()
        .assert_see_html("<strong>2026-11-02</strong>");
}

#[laravel::test]
async fn an_unknown_country_is_not_found(app: Application) {
    app.get("/calendar?country=XX").await.assert_not_found();
}

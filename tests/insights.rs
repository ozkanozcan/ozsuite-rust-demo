mod support;

use laravel::testing::prelude::*;

#[laravel::test(app = support::seeded_app)]
async fn posts_are_counted_per_month_and_drawn_as_svg(app: Application) {
    let response = app.get("/insights").await;

    response
        .assert_ok()
        .assert_see("Posts per month")
        .assert_see_html(r#"<rect class="bar""#);

    let total = 3 + app::seeders::GENERATED_POSTS;
    response.assert_see(&format!("{total} posts in the last six months"));
}

#[test]
fn bars_fill_the_chart_and_the_tallest_bar_is_full_height() {
    let values = vec![
        laravel_trend::TrendValue::new("2026-11", 2.0),
        laravel_trend::TrendValue::new("2026-12", 4.0),
    ];
    let bars = app::http::handlers::insights::bars(&values);

    assert_eq!(bars.len(), 2);
    assert!(bars[1].height > bars[0].height);
    assert!((bars[1].height - 2.0 * bars[0].height).abs() < 0.001);
}

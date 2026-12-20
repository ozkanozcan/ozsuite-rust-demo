use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    access, addresses, ai, barcodes, calendar, codes, developer, districts, graphql_demo, home, insights, locations,
    mails, notifications, payments, post_slugs, posts, provinces, qr_codes, redirects, shipping, validations, visitors,
    web_push,
};
use crate::seo;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/robots.txt", seo::robots);
    route.get("/sitemap.xml", seo::sitemap);
    route.get("/llms.txt", seo::llms);

    route.get("/address", addresses::create);
    route.post("/address", addresses::store);
    route.get("/address/provinces", provinces::index);
    route.get("/address/provinces/{province}/districts", districts::index);
    laravel_world::routes(route);

    route.get("/validation", validations::create);
    route.post("/validation", validations::store);
    route.post("/validation/image-captcha", validations::image_captcha);

    route.get("/codes", codes::show);
    route.get("/codes/qr.svg", qr_codes::show);
    route.get("/codes/qr.png", qr_codes::download);
    route.get("/codes/barcode.svg", barcodes::show);
    route.get("/codes/barcode.png", barcodes::download);

    route.get("/calendar", calendar::show);

    route.get("/posts", posts::index);
    route.get("/posts/create", posts::create);
    route.get("/posts/export.xlsx", posts::export_xlsx);
    route.get("/posts/export.csv", posts::export_csv);
    route.post("/posts", posts::store);
    route.get("/posts/{post}", posts::show);
    route.get("/posts/{post}/edit", posts::edit);
    route.post("/posts/{post}", posts::update);
    route.get("/blog/{slug}", post_slugs::show);
    route.get("/insights", insights::show);

    route.get("/access", access::show);
    route.post("/access/two-factor", access::enable_two_factor);
    route.post("/access/two-factor/verify", access::verify_two_factor);

    route.get("/visitor", visitors::show);
    route.get("/visitor/avatar.svg", visitors::avatar_svg);
    route.get("/visitor/avatar.png", visitors::avatar_png);
    route.get("/where-am-i", locations::show);

    route.get("/payments", payments::create);
    route.post("/payments", payments::store);
    route.get("/shipping", shipping::show);
    route.post("/shipping", shipping::store);
    route.post("/shipping/check", shipping::check);
    route.post("/shipping/{shipment}/advance", shipping::advance);

    route.get("/notifications", notifications::create);
    route.post("/notifications", notifications::store);
    route.post("/mail", mails::store);
    route.get("/web-push", web_push::show);
    route.post("/web-push/subscriptions", web_push::store);
    route.post("/web-push/subscriptions/delete", web_push::destroy);
    route.post("/web-push/test", web_push::test);
    route.get("/ai", ai::create);
    route.post("/ai/prompt", ai::prompt);
    route.post("/ai/geocode", ai::geocode);
    route.get("/graphql-demo", graphql_demo::show);
    route.get("/developer", developer::show);

    route.get("/admin/redirects", redirects::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

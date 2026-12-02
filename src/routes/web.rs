use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    addresses, barcodes, calendar, codes, districts, home, locations, mails, notifications, post_slugs, posts,
    provinces, qr_codes, redirects, validations,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.get("/address", addresses::create);
    route.post("/address", addresses::store);
    route.get("/address/provinces", provinces::index);
    route.get("/address/provinces/{province}/districts", districts::index);
    laravel_world::routes(route);

    route.get("/validation", validations::create);
    route.post("/validation", validations::store);

    route.get("/codes", codes::show);
    route.get("/codes/qr.svg", qr_codes::show);
    route.get("/codes/qr.png", qr_codes::download);
    route.get("/codes/barcode.svg", barcodes::show);
    route.get("/codes/barcode.png", barcodes::download);

    route.get("/calendar", calendar::show);

    route.get("/posts", posts::index);
    route.get("/posts/create", posts::create);
    route.post("/posts", posts::store);
    route.get("/posts/{post}", posts::show);
    route.get("/blog/{slug}", post_slugs::show);

    route.get("/where-am-i", locations::show);

    route.get("/notifications", notifications::create);
    route.post("/notifications", notifications::store);
    route.post("/mail", mails::store);

    route.get("/admin/redirects", redirects::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

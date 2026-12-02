use laravel_breadcrumbs::{BindsRoutes, Breadcrumbs};

use crate::http::handlers::{
    addresses, calendar, codes, home, locations, notifications, posts, redirects, validations,
};

/// The breadcrumb trail of every page, bound to the page's handler.
pub fn define(b: &mut Breadcrumbs) {
    b.define("home", |trail, _| {
        trail.push("Home", "/");
    });

    for (name, title, path) in [
        ("address", "Address form", "/address"),
        ("validation", "Validation playground", "/validation"),
        ("codes", "QR codes and barcodes", "/codes"),
        ("calendar", "Holidays and business days", "/calendar"),
        ("blog", "Blog", "/posts"),
        ("where-am-i", "Where am I", "/where-am-i"),
        ("notifications", "Notifications and mail", "/notifications"),
        ("redirects", "Redirects and missing URLs", "/admin/redirects"),
    ] {
        b.define(name, move |trail, _| {
            trail.parent("home");
            trail.push(title, path);
        });
    }

    b.define("new-post", |trail, _| {
        trail.parent("blog");
        trail.push_title("New post");
    });

    b.define("post", |trail, params| {
        trail.parent("blog");
        trail.push_title(params.string("title").unwrap_or_else(|| "Post".to_owned()));
    });

    b.bind_handler(home::show, "home")
        .bind_handler(addresses::create, "address")
        .bind_handler(addresses::store, "address")
        .bind_handler(validations::create, "validation")
        .bind_handler(validations::store, "validation")
        .bind_handler(codes::show, "codes")
        .bind_handler(calendar::show, "calendar")
        .bind_handler(posts::index, "blog")
        .bind_handler(posts::create, "new-post")
        .bind_handler(locations::show, "where-am-i")
        .bind_handler(notifications::create, "notifications")
        .bind_handler(notifications::store, "notifications")
        .bind_handler(redirects::index, "redirects");
}

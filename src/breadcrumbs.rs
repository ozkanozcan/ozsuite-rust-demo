use laravel_breadcrumbs::{BindsRoutes, Breadcrumbs};

use crate::http::handlers::{
    access, addresses, ai, calendar, codes, developer, graphql_demo, home, insights, languages, locations,
    notifications, payments, posts, redirects, shipping, validations, visitors, web_push,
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
        ("languages", "Languages", "/languages"),
        ("blog", "Blog", "/posts"),
        ("where-am-i", "Where am I", "/where-am-i"),
        ("notifications", "Notifications and mail", "/notifications"),
        ("redirects", "Redirects and missing URLs", "/admin/redirects"),
        ("insights", "Insights", "/insights"),
        ("access", "Roles, permissions and two-factor", "/access"),
        ("visitor", "Visitor", "/visitor"),
        ("payments", "Payments", "/payments"),
        ("shipping", "Shipping", "/shipping"),
        ("web-push", "Web Push", "/web-push"),
        ("ai", "AI and maps", "/ai"),
        ("graphql", "GraphQL", "/graphql-demo"),
        ("developer", "Developer tools", "/developer"),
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

    b.define("edit-post", |trail, _| {
        trail.parent("blog");
        trail.push_title("Edit post");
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
        .bind_handler(languages::show, "languages")
        .bind_handler(posts::index, "blog")
        .bind_handler(posts::create, "new-post")
        .bind_handler(locations::show, "where-am-i")
        .bind_handler(notifications::create, "notifications")
        .bind_handler(notifications::store, "notifications")
        .bind_handler(posts::edit, "edit-post")
        .bind_handler(insights::show, "insights")
        .bind_handler(access::show, "access")
        .bind_handler(access::verify_two_factor, "access")
        .bind_handler(visitors::show, "visitor")
        .bind_handler(payments::create, "payments")
        .bind_handler(payments::store, "payments")
        .bind_handler(shipping::show, "shipping")
        .bind_handler(shipping::check, "shipping")
        .bind_handler(web_push::show, "web-push")
        .bind_handler(ai::create, "ai")
        .bind_handler(ai::prompt, "ai")
        .bind_handler(ai::geocode, "ai")
        .bind_handler(graphql_demo::show, "graphql")
        .bind_handler(developer::show, "developer")
        .bind_handler(redirects::index, "redirects");
}

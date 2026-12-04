mod app;
mod breadcrumbs;
pub mod catalog;
pub mod config;
mod console;
pub mod demo;
pub mod http;
pub mod models;
pub mod notifications;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod seo;
pub mod shipping;
pub mod testing;

pub use app::{
    BOUNCER_TABLE_PREFIX, GEOIP_TEST_DATABASE, TURNSTILE_TEST_SECRET, TURNSTILE_TEST_SITE_KEY, configure, create,
};

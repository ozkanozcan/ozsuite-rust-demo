use laravel::prelude::*;
use laravel::view::View;
use laravel_geoip::GeoIp;

/// Addresses that the vendored MaxMind test database knows.
pub const TEST_IPS: &[&str] = &["81.2.69.142", "2.125.160.216", "89.160.20.112", "216.160.83.56"];

#[laravel::query]
pub struct LookupQuery {
    pub ip: Option<String>,
}

pub async fn show(geoip: Inject<GeoIp>, Query(query): Query<LookupQuery>, request: Request) -> View {
    let visitor_ip = request.ip().to_string();
    let visitor = geoip.locate_or_default(&visitor_ip).await;

    let (lookup, error) = match query.ip.as_deref().map(str::trim).filter(|ip| !ip.is_empty()) {
        Some(ip) => match geoip.locate(ip).await {
            Ok(location) => (Some(location), None),
            Err(error) => (None, Some(error.to_string())),
        },
        None => (None, None),
    };

    view(
        "where-am-i",
        data! {
            visitor_ip,
            visitor_default => visitor.default,
            visitor,
            ip => query.ip.unwrap_or_default(),
            lookup,
            error,
            test_ips => TEST_IPS,
            drivers => geoip.driver_names().join(", "),
        },
    )
}

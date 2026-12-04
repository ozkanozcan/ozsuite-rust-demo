use std::net::IpAddr;

use laravel::prelude::*;
use laravel::view::View;
use laravel_browser_detect::{Browser, Detection, Parser};
use laravel_cloudflare::CloudflareRequest;
use laravel_cloudflare::integration::CloudflareService;
use laravel_initials_avatar::AvatarFactory;
use serde::Serialize;

/// User-Agents to try, one per device class.
pub const SAMPLE_AGENTS: &[(&str, &str)] = &[
    (
        "iPhone",
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1",
    ),
    (
        "iPad",
        "Mozilla/5.0 (iPad; CPU OS 17_2 like Mac OS X) AppleWebKit/605.1.15 Version/17.2 Mobile/15E148 Safari/604.1",
    ),
    (
        "Windows",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    ),
    (
        "Googlebot",
        "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
    ),
];

pub const DEFAULT_NAME: &str = "Özkan Özcan";

#[laravel::query]
pub struct VisitorQuery {
    pub ua: Option<String>,
    pub ip: Option<String>,
    pub name: Option<String>,
}

/// What the page shows about one User-Agent.
#[derive(Debug, Serialize)]
pub struct Detected {
    pub user_agent: String,
    pub device_type: String,
    pub browser: String,
    pub engine: String,
    pub platform: String,
    pub device: String,
    pub flags: Vec<&'static str>,
}

impl Detected {
    fn from(detection: &Detection) -> Self {
        let flags = [
            ("mobile", detection.is_mobile()),
            ("tablet", detection.is_tablet()),
            ("desktop", detection.is_desktop()),
            ("bot", detection.is_bot()),
            ("in-app", detection.is_in_app()),
            ("Chrome", detection.is_chrome()),
            ("Firefox", detection.is_firefox()),
            ("Safari", detection.is_safari()),
            ("Edge", detection.is_edge()),
            ("Windows", detection.is_windows()),
            ("Mac", detection.is_mac()),
            ("Android", detection.is_android()),
        ]
        .into_iter()
        .filter_map(|(name, on)| on.then_some(name))
        .collect();

        Self {
            user_agent: detection.user_agent().to_owned(),
            device_type: detection.device_type().to_owned(),
            browser: detection.browser_name().to_owned(),
            engine: detection.browser_engine().to_owned(),
            platform: detection.platform_name().to_owned(),
            device: format!("{} {}", detection.device_family(), detection.device_model())
                .trim()
                .to_owned(),
            flags,
        }
    }
}

/// The Cloudflare check of one address.
#[derive(Debug, Serialize)]
pub struct RangeCheck {
    pub ip: String,
    pub valid: bool,
    pub cloudflare: bool,
}

/// laravel-browser-detect for this request and a pasted User-Agent, laravel-cloudflare's client address and range
/// check, and laravel-initials-avatar for a name.
pub async fn show(
    browser: Browser,
    parser: Inject<Parser>,
    cloudflare: Inject<CloudflareService>,
    Query(query): Query<VisitorQuery>,
    request: Request,
) -> View {
    let current = Detected::from(&browser);
    let ua = query.ua.as_deref().map(str::trim).filter(|ua| !ua.is_empty());
    let pasted = ua.map(|ua| Detected::from(&parser.parse(ua)));

    let ranges = cloudflare.ranges().await;
    let check_ip = query.ip.as_deref().map(str::trim).filter(|ip| !ip.is_empty());
    let range_check = check_ip.map(|ip| match ip.parse::<IpAddr>() {
        Ok(address) => RangeCheck {
            ip: ip.to_owned(),
            valid: true,
            cloudflare: ranges.contains(address),
        },
        Err(_) => RangeCheck {
            ip: ip.to_owned(),
            valid: false,
            cloudflare: false,
        },
    });

    let name = query
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_NAME)
        .to_owned();

    view(
        "visitor",
        data! {
            current,
            pasted,
            ua => ua.unwrap_or_default(),
            samples => SAMPLE_AGENTS,
            peer_ip => request.ip().to_string(),
            real_ip => request.real_ip().to_string(),
            behind_cloudflare => request.behind_cloudflare(),
            range_count => ranges.to_strings().len(),
            ip => check_ip.unwrap_or_default(),
            range_check,
            name,
        },
    )
}

#[laravel::query]
pub struct AvatarQuery {
    pub name: Option<String>,
    pub size: Option<u32>,
}

/// The initials avatar as SVG.
pub async fn avatar_svg(factory: Inject<AvatarFactory>, Query(query): Query<AvatarQuery>) -> Response {
    let size = avatar_size(&query);

    factory.make(avatar_name(&query)).set_size(size).svg_response()
}

/// The initials avatar as PNG, drawn with the bundled font.
pub async fn avatar_png(factory: Inject<AvatarFactory>, Query(query): Query<AvatarQuery>) -> laravel::Result<Response> {
    let size = avatar_size(&query);

    Ok(factory.make(avatar_name(&query)).set_size(size).png_response()?)
}

fn avatar_name(query: &AvatarQuery) -> String {
    query
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_NAME)
        .chars()
        .take(100)
        .collect()
}

fn avatar_size(query: &AvatarQuery) -> u32 {
    query.size.unwrap_or(128).clamp(16, 512)
}

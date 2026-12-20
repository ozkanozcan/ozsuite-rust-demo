//! Public demo mode, switched on with `DEMO_PUBLIC=true` for the hosted showcase. Off by default, so a local run
//! behaves as before.
//!
//! When it is on, no visitor action reaches a provider (messaging, mail, payments, OpenAI, geocoding, VIES and the
//! Turnstile siteverify call), writes are rate limited and capped, the GraphQL endpoint gets depth and complexity
//! limits, every response carries security headers and, off the indexable pages, a noindex header, and the database is rebuilt every few hours.

use laravel::config::{Config, Section};
use laravel::http::middleware::{LimitBody, Throttle};
use laravel::http::{MiddlewareConfig, Next, middleware};
use laravel::prelude::*;
use laravel::process;
use laravel::rate_limit::Limit;
use laravel::task::Ticks;
use laravel::time::ToSpan;
use laravel::validation::{Field, RuleError, ValidationRule};
use laravel_404to301::Redirect404Config;
use laravel_geoip::GeoipConfig;
use laravel_lighthouse::LighthouseConfig;
use laravel_revisionable::{Revision, Revisionable};
use laravel_turkiye_kargo::{ShipmentEventRecord, ShipmentRecord};

use crate::models::Post;
use crate::seo;

/// The `demo` configuration section.
#[derive(Debug, Clone, Section)]
pub struct DemoConfig {
    /// Run as the public demo.
    #[env("DEMO_PUBLIC", default = false)]
    pub public: bool,
    /// Minutes between two rebuilds of the database in public mode.
    #[env("DEMO_RESET_MINUTES", default = 360)]
    pub reset_minutes: u32,
    /// Hosts the application answers besides `APP_URL`'s, such as the custom domain and the `*.laravel.cloud`
    /// domain. Comma separated; `*.example.com` allows every subdomain.
    #[env("DEMO_HOSTS", separator = ",")]
    pub hosts: Vec<String>,
    /// Show the "Hire me" link in the navigation and the offer box above the footer.
    #[env("DEMO_CTA", default = false)]
    pub cta: bool,
    /// Cloudflare Web Analytics token. When set, the layout loads the cookieless beacon and the Content-Security-Policy
    /// allows it.
    #[env("DEMO_ANALYTICS_TOKEN", default = "")]
    pub analytics_token: String,
}

/// The banner every page shows in public mode.
pub const BANNER: &str = "Public demo: nothing is sent to any provider and the data resets regularly.";

/// The name of the tick that rebuilds the database.
pub const RESET_TICK: &str = "demo-reset-database";

/// Posts written by visitors that are kept; older ones are dropped when a new one is published.
pub const MAX_VISITOR_POSTS: u64 = 50;
/// Revisions kept in the post history.
pub const MAX_REVISIONS: u64 = 500;
/// Demo shipments kept on the shipping page.
pub const MAX_SHIPMENTS: u64 = 20;
/// Rows of `missing_urls` that laravel-404to301 may hold.
pub const MAX_MISSING_URLS: u64 = 500;

/// The largest request body, a post of 20,000 characters encoded as a form fits.
pub const MAX_BODY_BYTES: usize = 256 * 1024;
/// The largest GraphQL request body.
pub const MAX_GRAPHQL_BODY_BYTES: u64 = 16 * 1024;
/// The longest query string.
pub const MAX_QUERY_BYTES: usize = 2048;

/// The GraphQL limits of laravel-lighthouse.
pub const GRAPHQL_MAX_DEPTH: usize = 6;
pub const GRAPHQL_MAX_COMPLEXITY: usize = 200;
pub const GRAPHQL_MAX_PAGE: u64 = 50;

/// Requests per minute and client for state-changing requests, rendered images and the rest.
pub const WRITES_PER_MINUTE: u32 = 10;
pub const WRITES_PER_HOUR: u32 = 100;
pub const RENDERS_PER_MINUTE: u32 = 60;
pub const PAGES_PER_MINUTE: u32 = 120;

/// The Content-Security-Policy. The pages use inline `style` attributes but no inline script; the Turnstile widget
/// loads its script and frame from Cloudflare.
pub const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self' https://challenges.cloudflare.com; \
     style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; \
     frame-src https://challenges.cloudflare.com; object-src 'none'; base-uri 'self'; form-action 'self'; \
     frame-ancestors 'none'";

/// The Content-Security-Policy to send: [`CONTENT_SECURITY_POLICY`], plus the Cloudflare Web Analytics hosts when an
/// analytics token is set.
pub fn content_security_policy(analytics_token: &str) -> String {
    if analytics_token.is_empty() {
        return CONTENT_SECURITY_POLICY.to_owned();
    }

    CONTENT_SECURITY_POLICY
        .replace(
            "script-src 'self' https://challenges.cloudflare.com;",
            "script-src 'self' https://challenges.cloudflare.com https://static.cloudflareinsights.com;",
        )
        .replace(
            "connect-src 'self';",
            "connect-src 'self' https://cloudflareinsights.com;",
        )
}

/// Whether the application runs as the public demo.
pub fn is_public() -> bool {
    laravel::config().section::<DemoConfig>().public
}

fn public(config: &Config) -> bool {
    config.section::<DemoConfig>().public
}

/// Configuration overrides of public mode: only the local GeoIP database, a cap on recorded 404s and limits on
/// GraphQL queries.
pub fn configure(config: &mut Config) {
    if !public(config) {
        return;
    }

    let geoip = config.section_mut::<GeoipConfig>();
    geoip.driver = "maxmind_database".to_owned();
    geoip.fallback = Vec::new();
    if !std::path::Path::new(&geoip.database_path).exists() {
        geoip.database_path = crate::GEOIP_TEST_DATABASE.to_owned();
    }

    let redirects = config.section_mut::<Redirect404Config>();
    redirects.max_missing_urls = MAX_MISSING_URLS;

    let lighthouse = config.section_mut::<LighthouseConfig>();
    lighthouse.max_query_depth = GRAPHQL_MAX_DEPTH;
    lighthouse.max_query_complexity = GRAPHQL_MAX_COMPLEXITY;
    lighthouse.pagination_max_count = GRAPHQL_MAX_PAGE;
}

/// The middleware of public mode, and the allowed hosts when `DEMO_HOSTS` names more.
///
/// The client address is the framework's: on Laravel Cloud (`LARAVEL_CLOUD=1`) it trusts the proxy that calls the
/// application and takes the nearest `X-Forwarded-For` entry that proxy added, so `request.ip()`, and with it every
/// rate limit, is the visitor's address. Proxies are not configured here, so that default stays in place.
pub fn middleware(middleware: &mut MiddlewareConfig, config: &Config) {
    let extra = &config.section::<DemoConfig>().hosts;
    if !extra.is_empty() {
        middleware.trust_hosts(allowed_hosts(&config.app.url, extra));
    }

    if !public(config) {
        return;
    }

    middleware
        .append(LimitBody::bytes(MAX_BODY_BYTES))
        .prepend(throttle)
        .prepend(headers);
}

/// The hosts the application answers: `APP_URL`'s host and its subdomains, as the framework allows by default in
/// production, plus the extra ones.
pub fn allowed_hosts(app_url: &str, extra: &[String]) -> Vec<String> {
    let host = app_url
        .split_once("://")
        .map_or(app_url, |(_, rest)| rest)
        .split(['/', ':', '?', '#'])
        .next()
        .unwrap_or_default();

    let mut hosts = Vec::new();
    if !host.is_empty() {
        hosts.push(host.to_owned());
        hosts.push(format!("*.{host}"));
    }
    hosts.extend(
        extra
            .iter()
            .map(|host| host.trim().to_owned())
            .filter(|host| !host.is_empty()),
    );

    hosts
}

/// Rebuilds the database every `DEMO_RESET_MINUTES` in public mode.
pub fn ticks(ticks: &mut Ticks, config: &Config) {
    if !public(config) {
        return;
    }

    let minutes = i64::from(config.section::<DemoConfig>().reset_minutes.max(1));
    ticks
        .every(minutes.minutes(), reset_database)
        .name(RESET_TICK)
        .when(|host| host.is_server());
}

/// Rebuilds the database in the running server.
pub async fn reset_database() -> laravel::Result<()> {
    prepare_database().await?;
    tracing::info!("public demo: the database was reset");

    Ok(())
}

/// Drops every table, migrates and seeds, as `demo:start` does before it serves: the demo seeder and laravel-turkiye's
/// embedded provinces and districts. Each step runs this binary as a separate command.
pub async fn prepare_database() -> laravel::Result<()> {
    let program = std::env::current_exe()?.to_string_lossy().into_owned();

    process::run([program.as_str(), "migrate:fresh", "--seed", "--force"])
        .await?
        .ensure_successful()?;
    process::run([program.as_str(), "turkiye:seed"])
        .await?
        .ensure_successful()?;

    Ok(())
}

/// Security headers on every response, including error pages and static files, and `X-Robots-Tag: noindex, follow`
/// on every response that must stay out of the index, see [`seo::robots_directive`].
#[middleware]
pub async fn headers(request: Request, next: Next) -> Response {
    let config = laravel::config();
    let host = request.host();
    let method = request.method().as_str().to_owned();
    let path = request.path().to_owned();
    let origin = request.origin();

    let response = refuse_external_redirect(&origin, next.run(request).await);
    let robots = seo::robots_directive(&config, &host, &method, &path, response.status().as_u16());

    let response = match robots {
        Some(directive) => response.with_header("x-robots-tag", directive),
        None => response,
    };

    let policy = content_security_policy(&config.section::<DemoConfig>().analytics_token);

    response.with_headers([
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
        ("strict-transport-security", "max-age=31536000"),
        ("content-security-policy", &policy),
    ])
}

/// Rate limits per client: state-changing requests, rendered images and generators, and every other request. Also
/// refuses long query strings and large GraphQL bodies.
#[middleware]
pub async fn throttle(request: Request, next: Next) -> laravel::Result<Response> {
    if request.uri().query().is_some_and(|query| query.len() > MAX_QUERY_BYTES) {
        return Err(laravel::abort(414).context("The query string is too long for the public demo."));
    }

    let graphql = laravel::config().section::<LighthouseConfig>().route_uri == request.path();
    let declared = request
        .header("content-length")
        .and_then(|length| length.parse::<u64>().ok());
    if graphql && declared.is_some_and(|length| length > MAX_GRAPHQL_BODY_BYTES) {
        return Err(laravel::abort(413).context("The GraphQL request is too large for the public demo."));
    }

    let throttle = if !request.method().is_safe() {
        Throttle::per_minute(WRITES_PER_MINUTE)
            .and(Limit::per_hour(WRITES_PER_HOUR))
            .bucket("demo-writes")
    } else if graphql || is_expensive(request.path()) {
        Throttle::per_minute(RENDERS_PER_MINUTE).bucket("demo-renders")
    } else {
        Throttle::per_minute(PAGES_PER_MINUTE).bucket("demo-pages")
    };

    throttle.handle(request, next).await
}

/// Paths that render images or generate code on every request.
pub fn is_expensive(path: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "/codes",
        "/posts/export",
        "/visitor/avatar",
        "/captcha",
        "/developer",
        "/insights",
        "/graphql",
    ];

    PREFIXES.iter().any(|prefix| path.starts_with(prefix))
}

/// Stands in for the Turnstile siteverify call in public mode: the widget's token must be present, but it is not
/// sent to Cloudflare.
pub struct WidgetToken;

impl ValidationRule for WidgetToken {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(token) if !token.trim().is_empty() && token.len() <= 4096 => Ok(()),
            _ => Err(field.reject("Complete the captcha first.")),
        }
    }

    fn implicit(&self) -> bool {
        true
    }
}

/// Drops the oldest posts written by visitors (posts without an author) beyond [`MAX_VISITOR_POSTS`], with their
/// history, and the oldest revisions beyond [`MAX_REVISIONS`]. Returns how many posts were dropped.
pub async fn prune_posts() -> laravel::Result<usize> {
    let old = Post::query()
        .filter(Post::user_id.is_null())
        .order_by(Post::id.desc())
        .offset(MAX_VISITOR_POSTS)
        .limit(100)
        .get()
        .await?;
    let dropped = old.len();

    for post in old {
        post.revision_history()?.delete().await?;
        post.delete().await?;
    }

    if let Some(oldest_kept) = Revision::query()
        .order_by(Revision::id.desc())
        .offset(MAX_REVISIONS - 1)
        .first()
        .await?
    {
        Revision::query()
            .filter(Revision::id.lt(oldest_kept.id))
            .delete()
            .await?;
    }

    Ok(dropped)
}

/// Drops the oldest demo shipments beyond [`MAX_SHIPMENTS`], with their events.
pub async fn prune_shipments() -> laravel::Result<()> {
    let old: Vec<i64> = ShipmentRecord::query()
        .order_by(ShipmentRecord::id.desc())
        .offset(MAX_SHIPMENTS)
        .get()
        .await?
        .into_iter()
        .map(|shipment| shipment.id)
        .collect();

    if old.is_empty() {
        return Ok(());
    }

    ShipmentEventRecord::query()
        .filter(ShipmentEventRecord::shipment_id.is_in(old.clone()))
        .delete()
        .await?;
    ShipmentRecord::query()
        .filter(ShipmentRecord::id.is_in(old))
        .delete()
        .await?;

    Ok(())
}

/// Replaces a redirect that leaves the site with a `403`, so no redirect rule (laravel-404to301's, or any other) can
/// turn the demo into an open redirect.
fn refuse_external_redirect(origin: &str, response: Response) -> Response {
    if !response.status().is_redirection() {
        return response;
    }

    let location = response
        .headers()
        .get("location")
        .map(|location| location.to_str().unwrap_or_default().to_owned());
    match location {
        Some(location) if !stays_on_site(origin, &location) => {
            tracing::warn!(%location, "public demo: refused a redirect that leaves the site");
            "Redirects to other sites are disabled on the public demo.".with_status(StatusCode::FORBIDDEN)
        }
        _ => response,
    }
}

/// Whether a `Location` stays on this site: a [local target](is_local_target), or one on the request's own origin.
pub fn stays_on_site(origin: &str, location: &str) -> bool {
    match location.strip_prefix(origin) {
        Some("") => true,
        Some(path) => is_local_target(path),
        None => is_local_target(location),
    }
}

/// Whether a redirect target stays on this site: a relative path, with no scheme, no `//` and no backslash.
pub fn is_local_target(target: &str) -> bool {
    target.starts_with('/')
        && !target.starts_with("//")
        && !target.contains('\\')
        && !target.contains("://")
        && !target.chars().any(char::is_control)
}

/// The files the layout and the pages link from `public/`.
const ASSETS: [&str; 4] = [
    "public/css/app.css",
    "public/js/address.js",
    "public/js/graphql.js",
    "public/js/web-push.js",
];

/// A short version of the public assets, added to their URLs as `?v=`.
///
/// The assets are served with a one year, immutable cache, so a browser keeps
/// a stylesheet until its URL changes. The version is a hash of the files'
/// content, read once at startup: it changes exactly when an asset changes.
pub fn asset_version() -> String {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for path in ASSETS {
        std::fs::read(path).unwrap_or_default().hash(&mut hasher);
    }

    format!("{:08x}", hasher.finish() as u32)
}

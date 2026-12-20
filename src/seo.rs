//! Search engine and AI assistant discovery of the public demo: the canonical host, which pages are indexable, the
//! `<head>` metadata every page shares with its view, `robots.txt`, `sitemap.xml` and `llms.txt`.
//!
//! Only the home page and the pages of the navigation are indexable, and only on the canonical host. The same
//! application also answers on a `*.laravel.cloud` host, which must not compete with the custom domain.

use std::sync::OnceLock;

use laravel::config::Config;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel_breadcrumbs::json_ld_script;
use serde::Serialize;
use serde_json::json;

use crate::catalog::{self, PACKAGES};
use crate::demo::DemoConfig;
use crate::http::handlers::languages;

/// The GitHub repository of the demo.
pub const REPOSITORY: &str = "https://github.com/ozkanozcan/ozsuite-rust-demo";
/// The author's site and profile.
pub const AUTHOR_NAME: &str = "Özkan Özcan";
pub const AUTHOR_URL: &str = "https://ozkanozcan.com";
pub const AUTHOR_GITHUB: &str = "https://github.com/ozkanozcan";

/// The name of the site, for `og:site_name` and `llms.txt`.
pub const SITE_NAME: &str = "OzSuite for Laravel Rust";
/// The share image, relative to the canonical base URL. Raise `v` when the file changes: the CDN and the
/// social networks cache the image by its URL.
pub const IMAGE_PATH: &str = "/img/og.jpg?v=4";
pub const IMAGE_WIDTH: u32 = 1200;
pub const IMAGE_HEIGHT: u32 = 630;

/// The description of pages that have none of their own.
pub const DEFAULT_DESCRIPTION: &str = "A showcase application for the OzSuite community packages for Laravel Rust.";

/// The robots value of pages that must stay out of the index but may pass on links.
pub const NOINDEX: &str = "noindex, follow";

/// The date the process started, as `YYYY-MM-DD`, for the sitemap's `lastmod`.
static STARTED: OnceLock<String> = OnceLock::new();

/// Records the start date. Called while the application boots.
pub fn init() {
    started();
}

fn started() -> &'static str {
    // A timestamp prints as `2026-12-04T10:00:00Z`, UTC, so its first ten characters are the date.
    STARTED.get_or_init(|| Timestamp::now().to_string().chars().take(10).collect())
}

/// The canonical base URL without a trailing slash: `https://` and the first `DEMO_HOSTS` entry in public mode,
/// otherwise `APP_URL`.
pub fn canonical_base(config: &Config) -> String {
    let demo = config.section::<DemoConfig>();
    let host = demo
        .public
        .then(|| demo.hosts.first())
        .flatten()
        .map(|host| host.trim())
        .filter(|host| !host.is_empty());

    match host {
        Some(host) => format!("https://{host}"),
        None => config.app.url.trim_end_matches('/').to_owned(),
    }
}

/// The host of a URL, without scheme, credentials, port and path.
fn host_of(url: &str) -> &str {
    let authority = url
        .split_once("://")
        .map_or(url, |(_, rest)| rest)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);

    host.split(':').next().unwrap_or_default()
}

/// Whether the host the request was made to is the canonical one.
pub fn is_canonical_host(config: &Config, host: &str) -> bool {
    host.eq_ignore_ascii_case(host_of(&canonical_base(config)))
}

/// The title of the home page.
pub fn home_title() -> String {
    format!("OzSuite for Laravel Rust: {} packages in one live demo", PACKAGES.len())
}

/// The description of the home page.
pub fn home_description() -> String {
    format!(
        "A live Laravel Rust application that runs {} OzSuite community packages side by side: validation, notifications, payments, GraphQL, codes and more.",
        PACKAGES.len()
    )
}

/// Whether a path is the home page, a page of the navigation or a translated copy of one (`/tr/diller`), and so may
/// be indexed. A translated copy has its own canonical URL and is reached through the `hreflang` links.
pub fn is_indexable(path: &str) -> bool {
    path == "/" || catalog::pages().any(|page| page.path == path) || languages::page_of_translated_path(path).is_some()
}

/// The robots value a response needs, `None` when it may be indexed: the request is not a plain read, or it was made
/// to another host than the canonical one, or the path is not an indexable page, or the answer is not a success.
pub fn robots_directive(config: &Config, host: &str, method: &str, path: &str, status: u16) -> Option<&'static str> {
    let indexable = matches!(method, "GET" | "HEAD")
        && (200..300).contains(&status)
        && is_canonical_host(config, host)
        && is_indexable(path);

    (!indexable).then_some(NOINDEX)
}

/// What the layout needs for the `<head>`, shared with the views as `seo`.
#[derive(Debug, Clone, Serialize)]
pub struct Seo {
    /// The canonical URL of the page, empty when the page is unknown (error pages).
    pub canonical_url: String,
    pub description: String,
    /// The full title of the home page; other pages build theirs from their view's `title` block.
    pub home_title: Option<String>,
    pub site_name: &'static str,
    pub image_url: String,
    pub image_width: u32,
    pub image_height: u32,
    pub image_alt: String,
    /// The `<script type="application/ld+json">` element of the home page.
    pub json_ld: Option<String>,
}

impl Seo {
    /// The metadata of the page at `path`; `None` gives the defaults without a canonical URL.
    pub fn new(config: &Config, path: Option<&str>) -> Self {
        let base = canonical_base(config);
        let catalog_path = path.map(|path| languages::page_of_translated_path(path).unwrap_or(path));
        let page = catalog_path.and_then(|path| catalog::pages().find(|page| page.path == path));
        let home = path == Some("/");

        let description = match page {
            Some(page) => page.description.to_owned(),
            None if home => home_description(),
            None => DEFAULT_DESCRIPTION.to_owned(),
        };

        Self {
            canonical_url: path.map_or_else(String::new, |path| format!("{base}{path}")),
            json_ld: home.then(|| home_json_ld(&base, &description)),
            home_title: home.then(home_title),
            description,
            site_name: SITE_NAME,
            image_url: format!("{base}{IMAGE_PATH}"),
            image_width: IMAGE_WIDTH,
            image_height: IMAGE_HEIGHT,
            image_alt: format!(
                "{SITE_NAME}: a live demo of {} community packages with code and results side by side",
                PACKAGES.len()
            ),
        }
    }
}

/// The structured data of the home page: the site, its author and the source code, as one block.
fn home_json_ld(base: &str, description: &str) -> String {
    let person = format!("{AUTHOR_URL}/#person");

    json_ld_script(&json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "@id": format!("{base}/#website"),
                "name": SITE_NAME,
                "url": format!("{base}/"),
            },
            {
                "@type": "Person",
                "@id": person,
                "name": AUTHOR_NAME,
                "url": AUTHOR_URL,
                "sameAs": [AUTHOR_GITHUB],
            },
            {
                "@type": "SoftwareSourceCode",
                "name": "OzSuite Rust demo",
                "description": description,
                "codeRepository": REPOSITORY,
                "programmingLanguage": "Rust",
                "license": "https://opensource.org/licenses/MIT",
                "author": {"@id": person},
            },
        ],
    }))
}

/// The `robots.txt` of the canonical host: everything may be crawled except the GraphQL endpoint.
pub fn robots_txt(config: &Config, host: &str) -> String {
    if !is_canonical_host(config, host) {
        return "User-agent: *\nDisallow: /\n".to_owned();
    }

    let graphql = &config.section::<laravel_lighthouse::LighthouseConfig>().route_uri;
    let graphql = if graphql.starts_with('/') {
        graphql.clone()
    } else {
        format!("/{graphql}")
    };

    format!(
        "User-agent: *\nAllow: /\nDisallow: {graphql}$\nDisallow: {graphql}?\n\nSitemap: {}/sitemap.xml\n",
        canonical_base(config)
    )
}

/// The `sitemap.xml`: the home page and every indexable page.
pub fn sitemap_xml(config: &Config) -> String {
    let base = canonical_base(config);
    let lastmod = started();

    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for path in std::iter::once("/").chain(catalog::pages().map(|page| page.path)) {
        xml.push_str(&format!(
            "  <url>\n    <loc>{}</loc>\n    <lastmod>{lastmod}</lastmod>\n  </url>\n",
            escape_xml(&format!("{base}{path}"))
        ));
    }
    xml.push_str("</urlset>\n");

    xml
}

/// The `llms.txt`, as llmstxt.org describes it.
pub fn llms_txt(config: &Config) -> String {
    let base = canonical_base(config);

    let mut text = format!(
        "# {SITE_NAME}\n\n> A live Laravel Rust application that registers {} OzSuite community packages side by side \
         and shows how to use each one. It is a public demo: nothing is sent to any provider and the data resets \
         regularly.\n\n## Pages\n\n- [Home]({base}/): {}\n",
        PACKAGES.len(),
        home_description()
    );
    for page in catalog::pages() {
        text.push_str(&format!(
            "- [{}]({base}{}): {}\n",
            page.title, page.path, page.description
        ));
    }
    text.push_str(&format!(
        "\n## Source\n\n- [GitHub repository]({REPOSITORY}): the source code of this demo, MIT licensed\n\
         - [{AUTHOR_NAME}]({AUTHOR_URL}): the author's site\n"
    ));

    text
}

fn escape_xml(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `404` outside public mode, where none of these files exist.
fn public_only() -> laravel::Result<()> {
    if crate::demo::is_public() {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

pub async fn robots(request: Request) -> laravel::Result<Response> {
    public_only()?;

    Ok(robots_txt(&laravel::config(), &request.host()).with_header("content-type", "text/plain; charset=utf-8"))
}

pub async fn sitemap() -> laravel::Result<Response> {
    public_only()?;

    Ok(sitemap_xml(&laravel::config()).with_header("content-type", "application/xml"))
}

pub async fn llms() -> laravel::Result<Response> {
    public_only()?;

    Ok(llms_txt(&laravel::config()).with_header("content-type", "text/plain; charset=utf-8"))
}

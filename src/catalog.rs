use serde::Serialize;

/// One OzSuite package as listed on the home page.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Package {
    pub name: &'static str,
    pub summary: &'static str,
    pub group: &'static str,
    pub page: &'static str,
}

/// One demo page of the navigation.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Page {
    pub title: &'static str,
    pub path: &'static str,
    /// The meta description of the page, 110 to 155 characters, unique among the pages.
    pub description: &'static str,
}

/// A menu of the navigation.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PageGroup {
    pub title: &'static str,
    pub pages: &'static [Page],
}

const fn page(title: &'static str, path: &'static str, description: &'static str) -> Page {
    Page {
        title,
        path,
        description,
    }
}

/// The navigation, one menu per group.
pub const PAGE_GROUPS: &[PageGroup] = &[
    PageGroup {
        title: "Forms",
        pages: &[
            page(
                "Address",
                "/address",
                "An address form with dependent country, state and city dropdowns, Turkish provinces and districts, and postal codes checked per country.",
            ),
            page(
                "Validation",
                "/validation",
                "One form to try IBAN, EU VAT number, Turkish national ID and captcha validation rules from OzSuite packages for Laravel Rust, with live results.",
            ),
        ],
    },
    PageGroup {
        title: "Content",
        pages: &[
            page(
                "Blog",
                "/posts",
                "A small blog built with Laravel Rust: create and edit posts, sanitised rich text, short Sqids URLs, revision history, filtering and column sorting.",
            ),
            page(
                "Insights",
                "/insights",
                "Charts of blog posts grouped by period with one query, drawn as plain server-side SVG with no script and no chart library, using laravel-trend.",
            ),
            page(
                "Codes",
                "/codes",
                "Generate QR codes, 1D barcodes (Code 128, EAN, UPC) and UUIDs of versions 1 to 8, and inspect any UUID, with OzSuite packages for Laravel Rust.",
            ),
            page(
                "Calendar",
                "/calendar",
                "Look up public holidays and count business days for any country with the OzSuite holidays package, a date helper for Laravel Rust applications.",
            ),
            page(
                "Languages",
                "/languages",
                "Read one page in English, Turkish or German: locale URL prefixes, translated route segments and hreflang links from the OzSuite localized routes package.",
            ),
            page(
                "Redirects",
                "/admin/redirects",
                "Browse the missing URLs the app has recorded and the redirect rules that turn a 404 into a 301, using the OzSuite 404 to 301 package for Laravel Rust.",
            ),
        ],
    },
    PageGroup {
        title: "People",
        pages: &[
            page(
                "Access",
                "/access",
                "Compare the Bouncer and Laratrust authorization packages on the same seeded users, and try two-factor authentication with Google2FA codes.",
            ),
            page(
                "Visitor",
                "/visitor",
                "See what the server can tell about a visitor: browser, platform and device from the User-Agent, the client address behind Cloudflare, and an avatar.",
            ),
            page(
                "Where am I",
                "/where-am-i",
                "Look up a visitor address in a local MaxMind database with the OzSuite GeoIP package for Laravel Rust. The demo ships the tiny MaxMind test database.",
            ),
        ],
    },
    PageGroup {
        title: "Commerce",
        pages: &[
            page(
                "Payments",
                "/payments",
                "Preview checkout requests for Mollie, PayPal and PayTR with the OzSuite payment packages for Laravel Rust. Nothing is charged in the public demo.",
            ),
            page(
                "Shipping",
                "/shipping",
                "Create demo shipments, check their status and step through tracking events for Turkish carriers with the OzSuite shipping package for Laravel Rust.",
            ),
        ],
    },
    PageGroup {
        title: "Services",
        pages: &[
            page(
                "Notifications",
                "/notifications",
                "Preview Telegram, WhatsApp, push, SMS and mail notifications from the OzSuite channel packages for Laravel Rust. Nothing is sent in the public demo.",
            ),
            page(
                "Web Push",
                "/web-push",
                "Subscribe this browser to Web Push and send it a test notification with the OzSuite Web Push package for Laravel Rust: VAPID keys, encrypted payloads.",
            ),
            page(
                "AI and maps",
                "/ai",
                "Preview an OpenAI prompt and a Google geocoding request built by the OzSuite packages for Laravel Rust. The public demo shows requests, not replies.",
            ),
            page(
                "GraphQL",
                "/graphql-demo",
                "Run GraphQL queries against posts and users with the OzSuite Lighthouse package for Laravel Rust, a schema built from directives, with query limits.",
            ),
            page(
                "Developer",
                "/developer",
                "See migrations generated from the SQLite schema of this demo and seeders generated from its first rows, shown here instead of written to disk.",
            ),
        ],
    },
];

/// Every demo page, in the order of the navigation.
pub fn pages() -> impl Iterator<Item = &'static Page> {
    PAGE_GROUPS.iter().flat_map(|group| group.pages)
}

/// The navigation for the views.
pub fn page_groups() -> &'static [PageGroup] {
    PAGE_GROUPS
}

pub const PACKAGES: &[Package] = &[
    Package {
        name: "laravel-telegram",
        summary: "Telegram Bot API notification channel.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-whatsapp",
        summary: "WhatsApp Business Cloud API notification channel.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-twilio",
        summary: "Twilio SMS, MMS, WhatsApp and voice notifications.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-netgsm",
        summary: "NetGSM SMS notifications for Turkish numbers.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-iletimerkezi",
        summary: "İleti Merkezi SMS notifications for Turkish numbers.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-mutlucell",
        summary: "Mutlucell SMS notifications for Turkish numbers.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-fcm",
        summary: "Firebase Cloud Messaging push notifications over the HTTP v1 API.",
        group: "Messaging",
        page: "/notifications",
    },
    Package {
        name: "laravel-webpush",
        summary: "Web Push notifications with VAPID and encrypted payloads.",
        group: "Messaging",
        page: "/web-push",
    },
    Package {
        name: "laravel-mailgun",
        summary: "Mailgun mail transport for the framework's mailer.",
        group: "Mail",
        page: "/notifications",
    },
    Package {
        name: "laravel-postmark",
        summary: "Postmark mail transport with message streams and tracking.",
        group: "Mail",
        page: "/notifications",
    },
    Package {
        name: "laravel-sendgrid",
        summary: "SendGrid mail transport with templates and categories.",
        group: "Mail",
        page: "/notifications",
    },
    Package {
        name: "laravel-qrcode",
        summary: "QR codes as SVG or PNG, with view functions.",
        group: "Codes and ids",
        page: "/codes",
    },
    Package {
        name: "laravel-barcode",
        summary: "1D barcodes: Code 128, EAN, UPC, ITF and more.",
        group: "Codes and ids",
        page: "/codes",
    },
    Package {
        name: "laravel-sqids",
        summary: "Short, unique, URL-safe ids with Sqids and route binding.",
        group: "Codes and ids",
        page: "/posts",
    },
    Package {
        name: "laravel-uuid",
        summary: "UUID versions 1 to 8, parsing, validation and model keys.",
        group: "Codes and ids",
        page: "/codes",
    },
    Package {
        name: "laravel-hashids",
        summary: "Hashids, compatible with PHP vinkla/hashids.",
        group: "Codes and ids",
        page: "/posts",
    },
    Package {
        name: "laravel-slug",
        summary: "URL slugs for models, Turkish and German aware.",
        group: "Content",
        page: "/posts",
    },
    Package {
        name: "laravel-flash",
        summary: "Flash messages for the next page, with levels and overlays.",
        group: "Content",
        page: "/posts",
    },
    Package {
        name: "laravel-breadcrumbs",
        summary: "Breadcrumbs with HTML and JSON-LD output.",
        group: "Content",
        page: "/posts",
    },
    Package {
        name: "laravel-localized-routes",
        summary: "Locale URL prefixes, translated route segments and language negotiation.",
        group: "Content",
        page: "/languages",
    },
    Package {
        name: "laravel-purifier",
        summary: "HTML sanitizer with profiles and a view filter.",
        group: "Content",
        page: "/validation",
    },
    Package {
        name: "laravel-404to301",
        summary: "Redirect rules for missing URLs and a log of 404s.",
        group: "Content",
        page: "/admin/redirects",
    },
    Package {
        name: "laravel-captcha",
        summary: "reCAPTCHA, Turnstile, hCaptcha and image captchas.",
        group: "Validation",
        page: "/validation",
    },
    Package {
        name: "laravel-iban",
        summary: "IBAN and BIC validation rules and formatting.",
        group: "Validation",
        page: "/validation",
    },
    Package {
        name: "laravel-vat",
        summary: "EU, UK, Swiss and Norwegian VAT numbers, VIES checks and rates.",
        group: "Validation",
        page: "/validation",
    },
    Package {
        name: "laravel-national-ids",
        summary: "National identifiers of 30 countries, with masking.",
        group: "Validation",
        page: "/validation",
    },
    Package {
        name: "laravel-postcodes",
        summary: "Postal code validation and formatting for every country.",
        group: "Validation",
        page: "/address",
    },
    Package {
        name: "laravel-world",
        summary: "Countries, states and cities with JSON routes for dropdowns.",
        group: "Places and time",
        page: "/address",
    },
    Package {
        name: "laravel-turkiye",
        summary: "Turkish provinces, districts and postal code rules.",
        group: "Places and time",
        page: "/address",
    },
    Package {
        name: "laravel-geoip",
        summary: "IP geolocation with MaxMind, ipinfo and ip-api.",
        group: "Places and time",
        page: "/where-am-i",
    },
    Package {
        name: "laravel-holidays",
        summary: "Public holidays and business days for 26 countries.",
        group: "Places and time",
        page: "/calendar",
    },
    Package {
        name: "laravel-bouncer",
        summary: "Roles and abilities with ownership, forbids and multi-tenancy.",
        group: "Access control",
        page: "/access",
    },
    Package {
        name: "laravel-laratrust",
        summary: "Roles, permissions and teams with wildcard checks and middleware.",
        group: "Access control",
        page: "/access",
    },
    Package {
        name: "laravel-google2fa",
        summary: "TOTP two-factor authentication with QR codes and middleware.",
        group: "Access control",
        page: "/access",
    },
    Package {
        name: "laravel-browser-detect",
        summary: "Browser, platform and device detection from the User-Agent.",
        group: "Visitors",
        page: "/visitor",
    },
    Package {
        name: "laravel-cloudflare",
        summary: "The real client IP behind Cloudflare and its address ranges.",
        group: "Visitors",
        page: "/visitor",
    },
    Package {
        name: "laravel-initials-avatar",
        summary: "Initials avatars as SVG and PNG, plus Gravatar URLs.",
        group: "Visitors",
        page: "/visitor",
    },
    Package {
        name: "laravel-column-sortable",
        summary: "Sortable table columns from the query string, relations too.",
        group: "Data and queries",
        page: "/posts",
    },
    Package {
        name: "laravel-model-filter",
        summary: "Model filters built from request input.",
        group: "Data and queries",
        page: "/posts",
    },
    Package {
        name: "laravel-fastexcel",
        summary: "Spreadsheet import and export: xlsx, csv and ods.",
        group: "Data and queries",
        page: "/posts",
    },
    Package {
        name: "laravel-query-cache",
        summary: "Cached query results with tags and automatic flushing.",
        group: "Data and queries",
        page: "/posts",
    },
    Package {
        name: "laravel-revisionable",
        summary: "A revision history of model changes.",
        group: "Data and queries",
        page: "/posts",
    },
    Package {
        name: "laravel-trend",
        summary: "Aggregates per minute, day, week, month or year.",
        group: "Data and queries",
        page: "/insights",
    },
    Package {
        name: "laravel-lighthouse",
        summary: "A GraphQL server from a schema with Lighthouse directives.",
        group: "APIs and tools",
        page: "/graphql-demo",
    },
    Package {
        name: "laravel-openai",
        summary: "OpenAI API client with typed requests and streaming.",
        group: "APIs and tools",
        page: "/ai",
    },
    Package {
        name: "laravel-migration-generator",
        summary: "Migrations generated from an existing database.",
        group: "APIs and tools",
        page: "/developer",
    },
    Package {
        name: "laravel-seed-generator",
        summary: "Seeders generated from the rows of a table.",
        group: "APIs and tools",
        page: "/developer",
    },
    Package {
        name: "laravel-geocoder",
        summary: "Geocoding and reverse geocoding over seven providers.",
        group: "Places and time",
        page: "/ai",
    },
    Package {
        name: "laravel-paytr",
        summary: "PayTR iFrame API payments, callbacks and refunds.",
        group: "Commerce",
        page: "/payments",
    },
    Package {
        name: "laravel-mollie",
        summary: "Mollie payments, webhooks and Mollie Connect.",
        group: "Commerce",
        page: "/payments",
    },
    Package {
        name: "laravel-paypal-rest",
        summary: "PayPal REST API orders, subscriptions and webhooks.",
        group: "Commerce",
        page: "/payments",
    },
    Package {
        name: "laravel-turkiye-kargo",
        summary: "Turkish cargo carriers, tracking links and shipment tracking.",
        group: "Commerce",
        page: "/shipping",
    },
];

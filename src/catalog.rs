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
}

/// A menu of the navigation.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PageGroup {
    pub title: &'static str,
    pub pages: &'static [Page],
}

const fn page(title: &'static str, path: &'static str) -> Page {
    Page { title, path }
}

/// The navigation, one menu per group.
pub const PAGE_GROUPS: &[PageGroup] = &[
    PageGroup {
        title: "Forms",
        pages: &[page("Address", "/address"), page("Validation", "/validation")],
    },
    PageGroup {
        title: "Content",
        pages: &[
            page("Blog", "/posts"),
            page("Insights", "/insights"),
            page("Codes", "/codes"),
            page("Calendar", "/calendar"),
            page("Redirects", "/admin/redirects"),
        ],
    },
    PageGroup {
        title: "People",
        pages: &[
            page("Access", "/access"),
            page("Visitor", "/visitor"),
            page("Where am I", "/where-am-i"),
        ],
    },
    PageGroup {
        title: "Commerce",
        pages: &[page("Payments", "/payments"), page("Shipping", "/shipping")],
    },
    PageGroup {
        title: "Services",
        pages: &[
            page("Notifications", "/notifications"),
            page("AI and maps", "/ai"),
            page("GraphQL", "/graphql-demo"),
            page("Developer", "/developer"),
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
        name: "laravel-breadcrumbs",
        summary: "Breadcrumbs with HTML and JSON-LD output.",
        group: "Content",
        page: "/posts",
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

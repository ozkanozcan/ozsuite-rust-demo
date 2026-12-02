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

pub const PAGES: &[Page] = &[
    Page {
        title: "Address",
        path: "/address",
    },
    Page {
        title: "Validation",
        path: "/validation",
    },
    Page {
        title: "Codes",
        path: "/codes",
    },
    Page {
        title: "Calendar",
        path: "/calendar",
    },
    Page {
        title: "Blog",
        path: "/posts",
    },
    Page {
        title: "Where am I",
        path: "/where-am-i",
    },
    Page {
        title: "Notifications",
        path: "/notifications",
    },
    Page {
        title: "Redirects",
        path: "/admin/redirects",
    },
];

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
        summary: "reCAPTCHA, Cloudflare Turnstile and hCaptcha validation.",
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
];

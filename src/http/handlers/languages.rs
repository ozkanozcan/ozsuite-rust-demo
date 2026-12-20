//! The Languages page: laravel-localized-routes with English at `/languages`, Turkish at `/tr/diller` and German at
//! `/de/sprachen`.

use laravel::http::MiddlewareGroup;
use laravel::prelude::*;
use laravel::view::View;
use laravel_localized_routes::integration::{
    LocaleRoutes, LocalizationConfig, LocalizationServiceProvider, Localized, localization_redirect,
};
use laravel_localized_routes::{Alternate, MapTranslator};
use serde::Serialize;

use crate::seo;

/// The key of the translated route.
const ROUTE: &str = "routes.languages";

/// The URL segment of the page in each locale, English first. English is the default locale and has no prefix.
const SEGMENTS: [(&str, &str); 3] = [("en", "languages"), ("tr", "diller"), ("de", "sprachen")];

/// The path of the English page, the one in the catalog and the sitemap.
pub const PAGE: &str = "/languages";

/// The text of the page in each locale: a heading and a paragraph.
const TEXT: [(&str, &str, &str); 3] = [
    (
        "en",
        "Languages",
        "This page has one address per language. Pick a language in the selector: the address, this heading and this paragraph change with it.",
    ),
    (
        "tr",
        "Diller",
        "Bu sayfanın her dil için ayrı bir adresi var. Dil seçiciden bir dil seçince adres, bu başlık ve bu paragraf onunla birlikte değişir.",
    ),
    (
        "de",
        "Sprachen",
        "Diese Seite hat für jede Sprache eine eigene Adresse. Wenn Sie im Wahlmenü eine Sprache wählen, ändern sich die Adresse, diese Überschrift und dieser Absatz.",
    ),
];

/// The English page's path for a translated one (`/tr/diller` gives `/languages`), `None` for any other path.
pub fn page_of_translated_path(path: &str) -> Option<&'static str> {
    let (locale, segment) = path.strip_prefix('/')?.split_once('/')?;

    SEGMENTS
        .iter()
        .any(|&(code, translated)| code != "en" && code == locale && translated == segment)
        .then_some(PAGE)
}

/// The locales, the default one and the translated route, set in code so the demo needs no `.env`. The default
/// locale stays out of the URL.
pub fn configure(config: &mut LocalizationConfig) {
    config.locales = SEGMENTS.iter().map(|&(code, _)| code.to_owned()).collect();
    config.default_locale = Some("en".to_owned());
    config.hide_default_locale_in_url = true;
}

/// The provider with the translated route. Only `localization_redirect` runs, so `/en/languages` goes to
/// `/languages`. The session, cookie and `Accept-Language` redirects stay off: `/languages` always answers in English.
pub fn provider() -> LocalizationServiceProvider {
    let translations = SEGMENTS
        .iter()
        .fold(MapTranslator::new(), |translations, &(code, segment)| {
            translations.with(code, ROUTE, segment)
        });

    LocalizationServiceProvider::new()
        .translations(translations)
        .middleware(MiddlewareGroup::new().with(localization_redirect))
        .routes(routes)
}

fn routes(routes: &mut LocaleRoutes<'_>) {
    routes.get_t(ROUTE, show);
}

#[derive(Debug, Serialize)]
struct LanguageLink {
    code: String,
    tag: String,
    native: String,
    url: String,
    current: bool,
}

impl LanguageLink {
    fn new(alternate: &Alternate) -> Self {
        Self {
            code: alternate.locale.code.clone(),
            tag: alternate.locale.tag().to_owned(),
            native: alternate.locale.native.clone(),
            url: alternate.url.clone(),
            current: alternate.current,
        }
    }
}

pub async fn show(localized: Localized, request: Request) -> View {
    let locale = localized.locale().to_owned();
    let (heading, paragraph) = TEXT
        .iter()
        .find(|(code, ..)| *code == locale)
        .map_or((TEXT[0].1, TEXT[0].2), |(_, heading, paragraph)| (*heading, *paragraph));

    // The selector links to the host the visitor is on. The hreflang links name the canonical host, like the
    // canonical link of the page does.
    let selector: Vec<_> = localized.alternates().iter().map(LanguageLink::new).collect();
    let base = seo::canonical_base(&laravel::config());
    let canonical = localized
        .context()
        .clone()
        .root(base.clone())
        .url(format!("{base}{}", request.path()));
    let hreflang: Vec<_> = localized
        .localization()
        .alternates(&canonical)
        .iter()
        .map(LanguageLink::new)
        .collect();

    // What the Accept-Language header of this visitor would pick. The page does not redirect to it.
    let accept_language = request.header("accept-language").unwrap_or_default().to_owned();
    let negotiated = localized.localization().negotiate(&accept_language, "");

    view(
        "languages",
        data! {
            locale,
            native => localized.native().to_owned(),
            heading,
            paragraph,
            selector,
            hreflang,
            accept_language,
            negotiated,
        },
    )
}

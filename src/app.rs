use laravel::Application;
use laravel::config::Config;
use laravel::foundation::ApplicationBuilder;
use laravel_captcha::{CaptchaConfig, Driver};
use laravel_geoip::GeoipConfig;
use laravel_purifier::{Profile, PurifierConfig, Target};

use crate::http::middleware::share_page_context;
use crate::{breadcrumbs, catalog, routes};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers
                .add(laravel_404to301::Redirect404ServiceProvider)
                .add(laravel_barcode::BarcodeServiceProvider)
                .add(laravel_breadcrumbs::BreadcrumbsServiceProvider::new(
                    breadcrumbs::define,
                ))
                .add(laravel_captcha::CaptchaServiceProvider)
                .add(laravel_geoip::GeoipServiceProvider)
                .add(laravel_hashids::HashidsServiceProvider)
                .add(laravel_holidays::HolidaysServiceProvider)
                .add(laravel_iban::IbanServiceProvider)
                .add(laravel_iletimerkezi::IletimerkeziServiceProvider)
                .add(laravel_mailgun::MailgunServiceProvider)
                .add(laravel_mutlucell::MutlucellServiceProvider)
                .add(laravel_national_ids::NationalIdsServiceProvider)
                .add(laravel_netgsm::NetgsmServiceProvider)
                .add(laravel_postcodes::PostcodesServiceProvider)
                .add(laravel_postmark::PostmarkServiceProvider)
                .add(laravel_purifier::PurifierServiceProvider)
                .add(laravel_qrcode::QrCodeServiceProvider)
                .add(laravel_sendgrid::SendGridServiceProvider)
                .add(laravel_slug::SlugServiceProvider)
                .add(laravel_sqids::SqidsServiceProvider)
                .add(laravel_telegram::TelegramServiceProvider)
                .add(laravel_turkiye::TurkiyeServiceProvider)
                .add(laravel_twilio::TwilioServiceProvider)
                .add(laravel_vat::VatServiceProvider)
                .add(laravel_whatsapp::WhatsappServiceProvider)
                .add(laravel_world::WorldServiceProvider);
        })
        .with_config(|config, _| {
            use_demo_defaults(config);

            config.section_mut::<PurifierConfig>().profiles.insert(
                "blog".to_owned(),
                Profile::rich_text()
                    .add_tags(["mark"])
                    .target(Target::Blank)
                    .max_length(Some(20_000)),
            );
        })
        .with_views(|views, _| {
            views.share("packages", catalog::PACKAGES);
            views.share("pages", catalog::PAGES);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_page_context);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
}

/// Cloudflare's documented Turnstile test keys: the widget always passes and siteverify always succeeds.
pub const TURNSTILE_TEST_SITE_KEY: &str = "1x00000000000000000000AA";
pub const TURNSTILE_TEST_SECRET: &str = "1x0000000000000000000000000000000AA";

/// The MaxMind test database copied from laravel-geoip's tests, see `resources/geoip/README.md`.
pub const GEOIP_TEST_DATABASE: &str = "resources/geoip/GeoIP2-City-Test.mmdb";

/// Lets the demo run without a `.env`: Turnstile test keys and the vendored GeoIP test database, unless the
/// environment names real ones.
fn use_demo_defaults(config: &mut Config) {
    let captcha = config.section_mut::<CaptchaConfig>();
    if captcha.site_key.is_empty() && captcha.secret.is_empty() {
        captcha.driver = Driver::Turnstile;
        captcha.site_key = TURNSTILE_TEST_SITE_KEY.to_owned();
        captcha.secret = TURNSTILE_TEST_SECRET.to_owned();
    }

    let geoip = config.section_mut::<GeoipConfig>();
    if geoip.driver == "maxmind_database" && !std::path::Path::new(&geoip.database_path).exists() {
        geoip.database_path = GEOIP_TEST_DATABASE.to_owned();
    }
}

pub fn create() -> Application {
    configure().create()
}

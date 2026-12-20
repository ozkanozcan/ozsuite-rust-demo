use laravel::Application;
use laravel::config::Config;
use laravel::foundation::ApplicationBuilder;
use laravel_bouncer::BouncerConfig;
use laravel_captcha::{CaptchaConfig, Driver};
use laravel_cloudflare::{CloudflareServiceProvider, Ranges};
use laravel_geoip::GeoipConfig;
use laravel_google2fa::Google2FaConfig;
use laravel_laratrust::integration::{LaratrustConfig, LaratrustServiceProvider};
use laravel_lighthouse::{Lighthouse, LighthouseServiceProvider};
use laravel_localized_routes::integration::LocalizationConfig;
use laravel_purifier::{Profile, PurifierConfig, Target};
use laravel_query_cache::QueryCacheServiceProvider;
use laravel_turkiye_kargo::KargoService;

use crate::http::handlers::languages;
use crate::http::middleware::share_page_context;
use crate::models::{Post, User};
use crate::shipping::DemoCarriers;
use crate::{breadcrumbs, catalog, demo, routes, seo};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers
                .add(laravel_404to301::Redirect404ServiceProvider)
                .add(laravel_barcode::BarcodeServiceProvider)
                .add(laravel_bouncer::BouncerServiceProvider)
                .add(laravel_breadcrumbs::BreadcrumbsServiceProvider::new(
                    breadcrumbs::define,
                ))
                .add(laravel_browser_detect::BrowserDetectServiceProvider)
                .add(laravel_captcha::CaptchaServiceProvider)
                .add(cloudflare())
                .add(laravel_column_sortable::ColumnSortableServiceProvider)
                .add(laravel_fastexcel::FastExcelServiceProvider)
                .add(laravel_fcm::FcmServiceProvider)
                .add(laravel_flash::FlashServiceProvider)
                .add(laravel_geocoder::GeocoderServiceProvider)
                .add(laravel_geoip::GeoipServiceProvider)
                .add(laravel_google2fa::Google2FaServiceProvider)
                .add(laravel_hashids::HashidsServiceProvider)
                .add(laravel_holidays::HolidaysServiceProvider)
                .add(laravel_iban::IbanServiceProvider)
                .add(laravel_iletimerkezi::IletimerkeziServiceProvider)
                .add(laravel_initials_avatar::AvatarServiceProvider)
                .add(LaratrustServiceProvider)
                .add(
                    LighthouseServiceProvider::new(Lighthouse::new())
                        .model::<Post>()
                        .model::<User>(),
                )
                .add(languages::provider())
                .add(laravel_mailgun::MailgunServiceProvider)
                .add(laravel_migration_generator::MigrationGeneratorServiceProvider)
                .add(laravel_model_filter::ModelFilterServiceProvider)
                .add(laravel_mollie::MollieServiceProvider)
                .add(laravel_mutlucell::MutlucellServiceProvider)
                .add(laravel_national_ids::NationalIdsServiceProvider)
                .add(laravel_netgsm::NetgsmServiceProvider)
                .add(laravel_openai::OpenAIServiceProvider)
                .add(laravel_paypal_rest::PayPalServiceProvider)
                .add(laravel_paytr::PaytrServiceProvider)
                .add(laravel_postcodes::PostcodesServiceProvider)
                .add(laravel_postmark::PostmarkServiceProvider)
                .add(laravel_purifier::PurifierServiceProvider)
                .add(laravel_qrcode::QrCodeServiceProvider)
                .add(QueryCacheServiceProvider::new().observe::<Post>())
                .add(laravel_revisionable::RevisionableServiceProvider)
                .add(laravel_seed_generator::IseedServiceProvider)
                .add(laravel_sendgrid::SendGridServiceProvider)
                .add(laravel_slug::SlugServiceProvider)
                .add(laravel_sqids::SqidsServiceProvider)
                .add(laravel_telegram::TelegramServiceProvider)
                .add(laravel_turkiye::TurkiyeServiceProvider)
                .add(laravel_turkiye_kargo::KargoServiceProvider)
                .add(laravel_twilio::TwilioServiceProvider)
                .add(laravel_uuid::UuidServiceProvider)
                .add(laravel_vat::VatServiceProvider)
                .add(laravel_webpush::WebPushServiceProvider)
                .add(laravel_whatsapp::WhatsappServiceProvider)
                .add(laravel_world::WorldServiceProvider);
        })
        .with_config(|config, _| {
            use_demo_defaults(config);
            demo::configure(config);

            config.section_mut::<PurifierConfig>().profiles.insert(
                "blog".to_owned(),
                Profile::rich_text()
                    .add_tags(["mark"])
                    .target(Target::Blank)
                    .max_length(Some(20_000)),
            );

            languages::configure(config.section_mut::<LocalizationConfig>());

            // laravel-bouncer and laravel-laratrust both use the table names `roles` and `permissions`, so Bouncer's
            // four tables get a prefix. Laratrust runs with teams, which its migration needs to know up front, and with
            // the strict team check, so a role held in a team does not count outside it.
            config.section_mut::<BouncerConfig>().table_prefix = BOUNCER_TABLE_PREFIX.to_owned();
            let laratrust = config.section_mut::<LaratrustConfig>();
            laratrust.teams = true;
            laratrust.teams_strict_check = true;
        })
        .with_events(|events, _| {
            laravel_revisionable::listen::<Post>(events);
        })
        .with_views(|views, config| {
            views.share("demo_public", config.section::<demo::DemoConfig>().public);
            views.share("demo_cta", config.section::<demo::DemoConfig>().cta);
            views.share(
                "demo_analytics_token",
                config.section::<demo::DemoConfig>().analytics_token.clone(),
            );
            views.share("demo_banner", demo::BANNER);
            views.share("asset_version", demo::asset_version());
            views.share("packages", catalog::PACKAGES);
            views.share("packages_without_demo", catalog::PACKAGES_WITHOUT_DEMO);
            views.share("page_groups", catalog::page_groups());
            views.share("seo", seo::Seo::new(config, None));
            seo::init();
        })
        .with_middleware(|middleware, config| {
            middleware.append(laravel_cloudflare::integration::cloudflare_client_ip);
            middleware.web(|web| {
                web.append(share_page_context);
            });
            demo::middleware(middleware, config);
        })
        .with_ticks(demo::ticks)
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_services(|app| {
            app.singleton(async |_| Ok(DemoCarriers::default()));
        })
        .booted(|app| async move {
            // laravel-turkiye-kargo ships no carrier API driver yet, so every carrier gets the crate's fake driver.
            let kargo = app.resolve::<KargoService>().await?;
            for (carrier, driver) in app.resolve::<DemoCarriers>().await?.drivers() {
                kargo.extend(carrier, driver);
            }

            laravel::Result::Ok(())
        })
}

/// The prefix of laravel-bouncer's tables, see [`configure`].
pub const BOUNCER_TABLE_PREFIX: &str = "bouncer_";

/// Cloudflare's documented Turnstile test keys: the widget always passes and siteverify always succeeds.
pub const TURNSTILE_TEST_SITE_KEY: &str = "1x00000000000000000000AA";
pub const TURNSTILE_TEST_SECRET: &str = "1x0000000000000000000000000000000AA";

/// The MaxMind test database copied from laravel-geoip's tests, see `resources/geoip/README.md`.
pub const GEOIP_TEST_DATABASE: &str = "resources/geoip/GeoIP2-City-Test.mmdb";

/// laravel-cloudflare with the address ranges bundled in the crate, so the demo never downloads them. Drop the
/// callback to load the live lists from cloudflare.com (cached for 30 days, renewed by `cloudflare:reload`).
fn cloudflare() -> CloudflareServiceProvider {
    CloudflareServiceProvider::default().get_proxies_using(|| async { Ok(Ranges::bundled().to_strings()) })
}

/// Lets the demo run without a `.env`: Turnstile test keys and the vendored GeoIP test database, unless the
/// environment names real ones.
fn use_demo_defaults(config: &mut Config) {
    let captcha = config.section_mut::<CaptchaConfig>();
    if captcha.site_key.is_empty() && captcha.secret.is_empty() {
        captcha.driver = Driver::Turnstile;
        captcha.site_key = TURNSTILE_TEST_SITE_KEY.to_owned();
        captcha.secret = TURNSTILE_TEST_SECRET.to_owned();
    }

    let google2fa = config.section_mut::<Google2FaConfig>();
    if google2fa.issuer.as_deref().is_none_or(str::is_empty) {
        google2fa.issuer = Some("OzSuite demo".to_owned());
    }

    let geoip = config.section_mut::<GeoipConfig>();
    if geoip.driver == "maxmind_database" && !std::path::Path::new(&geoip.database_path).exists() {
        geoip.database_path = GEOIP_TEST_DATABASE.to_owned();
    }
}

pub fn create() -> Application {
    configure().create()
}

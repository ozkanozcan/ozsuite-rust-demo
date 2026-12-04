# OzSuite demo

A small showcase application for **OzSuite**, a family of open-source packages for
[Laravel Rust](https://laravel.com/rust) by Özkan Özcan. It registers all 46 packages in one real
application, proves they work together, and shows how to use each of them: validation rules, view
functions and filters, route model binding, model hooks, notification channels, mail transports,
console commands and database tables.

Live demo: [https://rustdemo.ozkanozcan.com](https://rustdemo.ozkanozcan.com)

The Laravel Go counterpart of this application is
[ozkanozcan/ozsuite-go-demo](https://github.com/ozkanozcan/ozsuite-go-demo).

OzSuite packages are community packages, not official Laravel packages. The full list lives at
[ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

> Laravel Rust (`laravel-rust` 0.1.6) and the OzSuite packages are in beta. APIs may change before 1.0.

## Screenshots

| Home | Access (bouncer, laratrust, google2fa) |
| --- | --- |
| ![All 46 packages on the home page](docs/screenshots/all-packages.png) | ![Roles and abilities tables](docs/screenshots/access.png) |

| Insights (trend) | Blog (filters, sorting, cache, revisions) |
| --- | --- |
| ![Posts per month as an SVG chart](docs/screenshots/insights.png) | ![Blog list with filters and sortable columns](docs/screenshots/blog.png) |

| GraphQL (lighthouse) | Shipping (turkiye-kargo) |
| --- | --- |
| ![GraphQL example queries](docs/screenshots/graphql.png) | ![Carrier list and tracking links](docs/screenshots/shipping.png) |

## Running it

You need Rust 1.99 or later. There is no frontend build step: the pages are MiniJinja views with
plain CSS and a few lines of JavaScript in `public/`.

```shell
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed     # SQLite in storage/app, demo posts and a redirect rule
cargo run -- turkiye:seed       # the 81 provinces and 973 districts of laravel-turkiye
cargo run
```

Then open <http://127.0.0.1:8000>.

`cargo run -- list` shows every command, including the ones the packages add (`holidays:list`,
`redirect:missing`, `vat:check`, `world:seed`, `telegram:test` and so on).

## Pages

| Page | URL | Packages |
| --- | --- | --- |
| Home: every package with a one-line description, its crates.io page and its demo | `/` | all |
| Address form: country, state and city dropdowns, il and ilçe for Türkiye, postal code rules | `/address` | laravel-world, laravel-turkiye, laravel-postcodes |
| Validation playground: IBAN and BIC, VAT number (offline, VIES on request), national ids with masking, captcha (Turnstile and the image captcha), HTML before and after sanitizing | `/validation` | laravel-iban, laravel-vat, laravel-national-ids, laravel-captcha, laravel-purifier |
| QR codes (SVG, PNG download) and barcodes (eight symbologies) | `/codes` | laravel-qrcode, laravel-barcode |
| Public holidays per country and year, business-day calculator, Türkiye by default | `/calendar` | laravel-holidays |
| Blog: Turkish slugs, Sqids ids in URLs, a PHP compatible Hashids example, breadcrumbs with JSON-LD, sanitized bodies, filters from the query string, sortable columns, a cached list and an edit form with revision history | `/posts` | laravel-slug, laravel-sqids, laravel-hashids, laravel-breadcrumbs, laravel-purifier, laravel-model-filter, laravel-column-sortable, laravel-query-cache, laravel-revisionable |
| Where am I: GeoIP lookup of the visitor and of any address | `/where-am-i` | laravel-geoip |
| Notifications and mail: a demo message through each channel, a demo email through the chosen mailer | `/notifications` | laravel-telegram, laravel-whatsapp, laravel-twilio, laravel-netgsm, laravel-iletimerkezi, laravel-mutlucell, laravel-mailgun, laravel-postmark, laravel-sendgrid |
| Insights: posts per month and per day as server-side SVG bar charts | `/insights` | laravel-trend |
| Access: roles and abilities, roles, permissions and teams as allowed and denied tables over seeded users, two-factor setup with a QR code and a code check | `/access` | laravel-bouncer, laravel-laratrust, laravel-google2fa, laravel-qrcode |
| Visitor: browser, platform and device of the current or a pasted User-Agent, the real client IP behind Cloudflare, initials avatars as SVG and PNG | `/visitor` | laravel-browser-detect, laravel-cloudflare, laravel-initials-avatar |
| GraphQL: a read-only schema over the posts with runnable example queries | `/graphql`, `/graphql-demo` | laravel-lighthouse |
| Payments: the request each provider would receive for a demo order | `/payments` | laravel-paytr, laravel-mollie, laravel-paypal-rest |
| Shipping: Turkish carriers, tracking number detection, tracking links and demo shipments | `/shipping` | laravel-turkiye-kargo |
| AI and geocoding: the request that would be sent for a prompt or an address | `/ai` | laravel-openai, laravel-geocoder |
| Developer tools: migrations and seeders generated from the demo's own database | `/developer` | laravel-migration-generator, laravel-seed-generator |
| Redirect rules and the log of missing URLs | `/admin/redirects` | laravel-404to301 |

Every page also uses laravel-breadcrumbs: the layout calls the `breadcrumbs()` and `breadcrumbs_json_ld()`
template functions, which render the trail of the matched route as HTML and as a JSON-LD `<script>`. Try <http://127.0.0.1:8000/old-post> (a 301
from a seeded laravel-404to301 rule) and any unknown URL (it shows up on `/admin/redirects`).

## Nothing is sent by default

The notifications page builds the real message of each channel and shows its JSON payload, but it
sends only through channels whose credentials are set. The payments and AI pages work the same way:
they show the request and call the provider only when its credentials are set (use test or sandbox
credentials). Email goes through the framework's `log`
mailer unless the chosen transport has credentials. To send for real, fill in the matching variables
in `.env` (never commit `.env`; only `.env.example` is in the repository):

| Package | Variables |
| --- | --- |
| laravel-telegram | `TELEGRAM_BOT_TOKEN` (and `TELEGRAM_CHAT_ID` or a chat id in the form) |
| laravel-whatsapp | `WHATSAPP_PHONE_NUMBER_ID`, `WHATSAPP_ACCESS_TOKEN` |
| laravel-twilio | `TWILIO_ACCOUNT_SID`, `TWILIO_AUTH_TOKEN`, `TWILIO_FROM` |
| laravel-netgsm | `NETGSM_USERCODE`, `NETGSM_PASSWORD`, `NETGSM_HEADER` |
| laravel-iletimerkezi | `ILETIMERKEZI_KEY`, `ILETIMERKEZI_HASH`, `ILETIMERKEZI_SENDER` |
| laravel-mutlucell | `MUTLUCELL_USERNAME`, `MUTLUCELL_PASSWORD` |
| laravel-mailgun | `MAILGUN_DOMAIN`, `MAILGUN_SECRET` |
| laravel-postmark | `POSTMARK_API_KEY` |
| laravel-sendgrid | `SENDGRID_API_KEY` |
| laravel-paytr | `PAYTR_MERCHANT_ID`, `PAYTR_MERCHANT_KEY`, `PAYTR_MERCHANT_SALT` |
| laravel-mollie | `MOLLIE_KEY` |
| laravel-paypal-rest | `PAYPAL_SANDBOX_CLIENT_ID`, `PAYPAL_SANDBOX_CLIENT_SECRET` |
| laravel-openai | `OPENAI_API_KEY` (and `OPENAI_ORGANIZATION`) |
| laravel-geocoder | `GOOGLE_MAPS_API_KEY`, or `GEOCODER_PROVIDERS=nominatim` with `NOMINATIM_USER_AGENT` |

The VAT field is checked offline (format and check digit). Only when the "check it online" box is
ticked does the rule call the European Commission's VIES service.

## Test keys and test data

- **Captcha.** `.env.example` uses Cloudflare Turnstile's documented
  [test keys](https://developers.cloudflare.com/turnstile/troubleshooting/testing/): site key
  `1x00000000000000000000AA` and secret `1x0000000000000000000000000000000AA`. The widget always
  passes and siteverify always succeeds, so the form works locally without an account. The app falls
  back to the same keys when `CAPTCHA_SITE_KEY` and `CAPTCHA_SECRET` are both empty. Use real keys in
  production.
- **GeoIP.** `resources/geoip/GeoIP2-City-Test.mmdb` is MaxMind's tiny test database (fake records,
  Apache-2.0 or MIT), copied from laravel-geoip's tests; see `resources/geoip/README.md`. Try
  `81.2.69.142` or `89.160.20.112`. Your own address resolves to the default location. For real
  lookups run `cargo run -- geoip:update` with a MaxMind account and point `GEOIP_DATABASE_PATH` at the
  downloaded file.
- **National ids.** The examples on the page (TR TCKN `10000000146`, BR CPF `111.444.777-35`, ES DNI
  `12345678Z`) are synthetic.

## Public demo

The demo runs publicly at <https://rustdemo.ozkanozcan.com> with `DEMO_PUBLIC=true` (off by default, so a local
run is unchanged). Public mode (`src/demo.rs`) changes this:

- Nothing is sent to a provider, whatever credentials are set: notifications, mail (log mailer only), payments,
  OpenAI, geocoding and the VIES check show their request preview, and the Turnstile token is not sent to
  Cloudflare's siteverify. GeoIP uses only the local MaxMind database.
- Rate limits per client with the framework's `Throttle`: 10 state-changing requests a minute (100 an hour),
  60 rendered images, GraphQL queries and generators a minute, 120 other requests a minute. Bodies are capped at
  256 KB (GraphQL at 16 KB), query strings at 2 KB, GraphQL queries at depth 6 and complexity 200.
- Visitor posts are capped at 50 (the oldest is dropped), the post history at 500 revisions, demo shipments at
  20 and recorded missing URLs at 500. Redirects that leave the site are refused.
- Every response carries a Content-Security-Policy and other security headers. Rate limits use the client address
  the framework takes from Laravel Cloud's proxy (`X-Forwarded-For`, trusted only on Cloud).
- Search engines and AI assistants may index the home page and the pages of the navigation, on the canonical
  host only: `https://` plus the first `DEMO_HOSTS` entry (otherwise `APP_URL`). Every other response (other hosts
  such as `*.laravel.cloud`, single posts, images, API endpoints, error pages) carries
  `X-Robots-Tag: noindex, follow`. The pages have a canonical link, their own meta description and Open Graph and
  Twitter tags; the home page adds JSON-LD. `/robots.txt` allows crawling (except the GraphQL endpoint) and names
  `/sitemap.xml` on the canonical host and disallows everything elsewhere; `/llms.txt` lists the pages for AI
  assistants. Descriptions live next to the page catalog in `src/catalog.rs`, the rest in `src/seo.rs`.
- The SQLite database lives on the instance's ephemeral disk: `demo:start` runs `migrate:fresh --seed` and
  `turkiye:seed` whenever an instance starts, and a tick rebuilds it in the running server every 6 hours
  (`DEMO_RESET_MINUTES`).
- Every page shows a banner saying so.
- Cloudflare Web Analytics (cookieless) loads when `DEMO_ANALYTICS_TOKEN` is set; the Content-Security-Policy
  then also allows its two hosts.

It runs on [Laravel Cloud](https://laravel.com/cloud/docs/deploy-guides/laravel-rust), which builds it from this
repository: a Flex 512 MiB instance with scale to zero, one replica and no database, cache or queue resource. The
environment's settings:

- Build commands: `cargo build --release` only (remove the pre-filled `npm` lines, the demo has no `package.json`).
- Deploy commands: none.
- Start command: `ozsuite-demo demo:start`. It builds a fresh SQLite database in `storage/app`, then serves on
  `PORT`; waking from scale to zero runs it again.
- Health checks: startup and readiness on `/up`, liveness on the default check. `/up` answers before any
  middleware, so neither the host check, the rate limits nor the database affect it.
- Environment variables, besides the ones Cloud sets (`APP_KEY`, `APP_ENV`, `APP_DEBUG`, `APP_URL`, `PORT`,
  `LOG_CHANNEL`, `LARAVEL_CLOUD`):

  ```ini
  DEMO_PUBLIC=true
  DEMO_HOSTS=rustdemo.ozkanozcan.com,*.laravel.cloud
  DEMO_ANALYTICS_TOKEN=<token>
  SESSION_DRIVER=database
  CACHE_STORE=database
  QUEUE_CONNECTION=sync
  MAIL_MAILER=log
  SESSION_SECURE_COOKIE=true
  ```

- Custom domain: `rustdemo.ozkanozcan.com`, added in the environment's network settings. In production the
  application answers only `APP_URL`'s host and the hosts in `DEMO_HOSTS`, so both the custom domain and the
  `*.laravel.cloud` domain work.

## Packages from crates.io

Every OzSuite package comes from crates.io by version (`laravel-telegram = "0.1"` and so on). To try local
changes to a package, add a `[patch.crates-io]` section that points it at a local checkout.

## Tests and checks

```shell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The integration tests boot the application with the framework's testing utilities and an in-memory
SQLite database. They check that every page answers 200 and that each demo works: validation passes
and failures, QR codes as SVG and PNG, the Turkish holidays of 2026 (including 2026-03-20), the slug of
"Çalışma Şekli" (`calisma-sekli`), Sqids round trips, the 301 of `/old-post`, the missing-URL log,
sanitized HTML, the GeoIP test addresses, and notifications and mail through the framework's fakes.
No test touches the network: the Turnstile siteverify is answered by the framework's `client::fake()`.

## Project layout

- `src/app.rs`: the providers of all 46 packages, demo defaults, a purifier profile, middleware and routes.
- `src/breadcrumbs.rs`: the breadcrumb definitions, bound to the handlers.
- `src/catalog.rs`: the package list of the home page.
- `src/demo.rs`: public demo mode (`DEMO_PUBLIC`).
- `src/http/handlers/`: one module per resource.
- `src/models/post.rs`: the `Post` model with the slug hooks and the Sqids route binding.
- `src/notifications.rs`: the demo notifications and their payload previews.
- `database/`: migrations and the demo seeder.
- `resources/views/`: the MiniJinja views; `public/`: CSS and JavaScript.

The application started from the official Laravel Rust application skeleton, with the Inertia and
React frontend removed.

## Support and collaboration

I build and maintain these packages. If you need support, a custom port of a Laravel package, or help moving a
project to Laravel Rust, I am available for consulting and collaboration: [get in touch](https://ozkanozcan.com/#contact).

## License

MIT, see [LICENSE.md](LICENSE.md). Author: Özkan Özcan.

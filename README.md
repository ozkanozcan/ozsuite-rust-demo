# OzSuite demo

A small showcase application for **OzSuite**, a family of open-source packages for
[Laravel Rust](https://laravel.com/rust) by Özkan Özcan. It registers all 26 packages in one real
application, proves they work together, and shows how to use each of them: validation rules, view
functions and filters, route model binding, model hooks, notification channels, mail transports,
console commands and database tables.

OzSuite packages are community packages, not official Laravel packages. The full list lives at
[ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

> Laravel Rust (`laravel-rust` 0.1.4) and the OzSuite packages are in beta. APIs may change before 1.0.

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
| Validation playground: IBAN and BIC, VAT number (offline, VIES on request), national ids with masking, captcha, HTML before and after sanitizing | `/validation` | laravel-iban, laravel-vat, laravel-national-ids, laravel-captcha, laravel-purifier |
| QR codes (SVG, PNG download) and barcodes (eight symbologies) | `/codes` | laravel-qrcode, laravel-barcode |
| Public holidays per country and year, business-day calculator, Türkiye by default | `/calendar` | laravel-holidays |
| Blog: Turkish slugs, Sqids ids in URLs, a PHP compatible Hashids example, breadcrumbs with JSON-LD, sanitized bodies | `/posts` | laravel-slug, laravel-sqids, laravel-hashids, laravel-breadcrumbs, laravel-purifier |
| Where am I: GeoIP lookup of the visitor and of any address | `/where-am-i` | laravel-geoip |
| Notifications and mail: a demo message through each channel, a demo email through the chosen mailer | `/notifications` | laravel-telegram, laravel-whatsapp, laravel-twilio, laravel-netgsm, laravel-iletimerkezi, laravel-mutlucell, laravel-mailgun, laravel-postmark, laravel-sendgrid |
| Redirect rules and the log of missing URLs | `/admin/redirects` | laravel-404to301 |

Every page also uses laravel-breadcrumbs: the layout calls the `breadcrumbs()` and `breadcrumbs_json_ld()`
template functions, which render the trail of the matched route as HTML and as a JSON-LD `<script>`. Try <http://127.0.0.1:8000/old-post> (a 301
from a seeded laravel-404to301 rule) and any unknown URL (it shows up on `/admin/redirects`).

## Nothing is sent by default

The notifications page builds the real message of each channel and shows its JSON payload, but it
sends only through channels whose credentials are set. Email goes through the framework's `log`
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

## Local packages and crates.io

`Cargo.toml` depends on every package by version (`laravel-telegram = "0.1"` and so on) and adds a
`[patch.crates-io]` section that maps each of them to its local checkout in `../laravel-<x>-rust`. The
application builds today, even though some packages are not published yet. Once every package is on
crates.io, delete the `[patch.crates-io]` section and the same `Cargo.toml` builds from the registry.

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

- `src/app.rs`: the providers of all 26 packages, demo defaults, a purifier profile, middleware and routes.
- `src/breadcrumbs.rs`: the breadcrumb definitions, bound to the handlers.
- `src/catalog.rs`: the package list of the home page.
- `src/http/handlers/`: one module per resource.
- `src/models/post.rs`: the `Post` model with the slug hooks and the Sqids route binding.
- `src/notifications.rs`: the demo notifications and their payload previews.
- `database/`: migrations and the demo seeder.
- `resources/views/`: the MiniJinja views; `public/`: CSS and JavaScript.

The application started from the official Laravel Rust application skeleton, with the Inertia and
React frontend removed.

## License

MIT, see [LICENSE.md](LICENSE.md). Author: Özkan Özcan.

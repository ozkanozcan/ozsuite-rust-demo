use app::notifications::{ChatAlert, PushAlert, SmsAlert};
use laravel::mail::{self, Message};
use laravel::notification;
use laravel::testing::prelude::*;

#[laravel::test]
async fn without_credentials_only_the_payload_is_shown(app: Application) {
    let notifications = notification::fake();

    for channel in app::notifications::CHANNELS {
        app.post("/notifications")
            .form([
                ("channel", *channel),
                ("to", "05321234567"),
                ("text", "Siparişiniz yola çıktı."),
            ])
            .await
            .assert_ok()
            .assert_see("Preview only")
            .assert_see("Siparişiniz yola çıktı.");
    }

    notifications.assert_nothing_sent();
}

#[laravel::test]
async fn the_page_offers_firebase_cloud_messaging(app: Application) {
    app.get("/notifications")
        .await
        .assert_ok()
        .assert_see("fcm (preview only)")
        .assert_see("laravel-fcm");
}

#[laravel::test]
async fn the_fcm_preview_is_the_http_v1_request_body(app: Application) {
    let notifications = notification::fake();

    app.post("/notifications")
        .form([
            ("channel", "fcm"),
            ("to", "device-token-123"),
            ("text", "Siparişiniz yola çıktı."),
        ])
        .await
        .assert_ok()
        .assert_see("Preview only")
        .assert_see("&quot;message&quot;")
        .assert_see("&quot;token&quot;: &quot;device-token-123&quot;")
        .assert_see("&quot;title&quot;: &quot;OzSuite demo&quot;")
        .assert_see("&quot;body&quot;: &quot;Siparişiniz yola çıktı.&quot;");

    notifications.assert_nothing_sent();
}

fn app_with_telegram_and_netgsm() -> Application {
    app::testing::configure()
        .with_envs([
            ("TELEGRAM_BOT_TOKEN", "123456:test-token"),
            ("NETGSM_USERCODE", "8500000000"),
            ("NETGSM_PASSWORD", "test-password"),
            ("NETGSM_HEADER", "OZSUITE"),
        ])
        .create()
}

#[laravel::test(app = app_with_telegram_and_netgsm)]
async fn configured_channels_send_through_the_framework(app: Application) {
    let notifications = notification::fake();

    app.post("/notifications")
        .form([("channel", "telegram"), ("to", "-1001234567"), ("text", "Merhaba")])
        .await
        .assert_ok()
        .assert_see("Sent through telegram.");

    app.post("/notifications")
        .form([("channel", "netgsm"), ("to", "05321234567"), ("text", "Merhaba")])
        .await
        .assert_ok()
        .assert_see("Sent through netgsm.");

    notifications
        .assert_sent_where::<ChatAlert>(|sent| sent.notification().channel == "telegram")
        .assert_sent_where::<SmsAlert>(|sent| sent.notification().channel == "netgsm");
}

fn app_with_fcm() -> Application {
    app::testing::configure()
        .with_env("FCM_CREDENTIALS_JSON", r#"{"type":"service_account"}"#)
        .create()
}

#[laravel::test(app = app_with_fcm)]
async fn a_configured_fcm_channel_sends_through_the_framework(app: Application) {
    let notifications = notification::fake();

    app.get("/notifications").await.assert_ok().assert_see("fcm (live)");

    app.post("/notifications")
        .form([("channel", "fcm"), ("to", "device-token-123"), ("text", "Merhaba")])
        .await
        .assert_ok()
        .assert_see("Sent through fcm.");

    notifications.assert_sent_where::<PushAlert>(|sent| sent.notification().text == "Merhaba");
}

#[laravel::test]
async fn unknown_channels_are_rejected(app: Application) {
    app.post("/notifications")
        .from("/notifications")
        .form([("channel", "pigeon"), ("to", "1"), ("text", "x")])
        .await
        .assert_redirect_back_with_errors(&["channel"]);
}

#[laravel::test]
async fn mail_goes_to_the_log_mailer_without_credentials(app: Application) {
    let mail = mail::fake();

    app.post("/mail")
        .form([
            ("mailer", "postmark"),
            ("to", "jane@example.com"),
            ("subject", "Hello from OzSuite"),
            ("body", "A demo email."),
        ])
        .await
        .assert_ok()
        .assert_see("Log only")
        .assert_see("Subject: Hello from OzSuite");

    mail.assert_sent_where::<Message>(|sent| sent.has_to("jane@example.com") && sent.subject() == "Hello from OzSuite");
}

fn app_with_sendgrid() -> Application {
    app::testing::configure()
        .with_env("SENDGRID_API_KEY", "SG.test-key")
        .create()
}

#[laravel::test(app = app_with_sendgrid)]
async fn a_configured_mailer_is_marked_live(app: Application) {
    let mail = mail::fake();

    app.get("/notifications")
        .await
        .assert_ok()
        .assert_see("sendgrid (live)");

    app.post("/mail")
        .form([
            ("mailer", "sendgrid"),
            ("to", "jane@example.com"),
            ("subject", "Hi"),
            ("body", "Hello"),
        ])
        .await
        .assert_ok()
        .assert_see("Sent through sendgrid.");

    mail.assert_sent::<Message>();
}

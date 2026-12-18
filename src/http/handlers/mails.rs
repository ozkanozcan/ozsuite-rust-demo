use laravel::mail::{self, Message};
use laravel::prelude::*;
use laravel::view::View;
use laravel_mailgun::MailgunConfig;
use laravel_postmark::PostmarkConfig;
use laravel_sendgrid::SendGridConfig;

use crate::http::handlers::notifications::{Outcome, page};

pub const MAILERS: &[&str] = &["mailgun", "postmark", "sendgrid"];

#[laravel::input]
#[validate(anyone)]
pub struct MailInput {
    #[validate(required, one_of(["mailgun", "postmark", "sendgrid"]))]
    pub mailer: String,
    #[validate(required, email, max_length(150))]
    pub to: String,
    #[validate(required, max_length(150))]
    pub subject: String,
    #[validate(required, max_length(5000))]
    pub body: String,
}

pub async fn store(Valid(input): Valid<MailInput>) -> laravel::Result<View> {
    let email = mail::render(message(&input))?;
    let payload = format!(
        "To: {}\nSubject: {}\n\n{}",
        input.to,
        email.subject(),
        email.text().unwrap_or_default()
    );

    // Without credentials the email goes to the log mailer, so nothing leaves the machine...
    let configured = is_configured(&input.mailer);
    let mailer = if configured { input.mailer.as_str() } else { "log" };
    let error = mail::to(input.to.as_str())
        .mailer(mailer)
        .send(message(&input))
        .await
        .err()
        .map(|error| error.to_string());

    let outcome = Outcome {
        target: input.mailer.clone(),
        sent: configured && error.is_none(),
        payload,
        error,
    };

    Ok(page(None, Some(outcome)))
}

/// Whether the credentials of a mailer are set, so a real email can go out. Never on the public demo.
pub fn is_configured(mailer: &str) -> bool {
    if crate::demo::is_public() {
        return false;
    }

    let config = laravel::config();

    match mailer {
        "mailgun" => {
            let mailgun = config.section::<MailgunConfig>();
            !mailgun.domain.is_empty() && !mailgun.secret.is_empty()
        }
        "postmark" => !config.section::<PostmarkConfig>().token.is_empty(),
        "sendgrid" => config
            .section::<SendGridConfig>()
            .api_key
            .as_deref()
            .is_some_and(|key| !key.is_empty()),
        _ => false,
    }
}

fn message(input: &MailInput) -> Message {
    Message::new()
        .subject(&input.subject)
        .text(&input.body)
        .html(format!("<p>{}</p>", laravel_purifier::clean(&input.body)))
        .tag("demo", "ozsuite")
}

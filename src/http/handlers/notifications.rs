use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::http::handlers::mails::MAILERS;
use crate::notifications::{self, CHANNELS, DemoRecipient};

#[laravel::input]
#[validate(anyone)]
pub struct NotificationInput {
    #[validate(
        required,
        one_of(["telegram", "whatsapp", "fcm", "twilio", "netgsm", "iletimerkezi", "mutlucell"])
    )]
    pub channel: String,
    #[validate(required, max_length(255))]
    pub to: String,
    #[validate(required, max_length(500))]
    pub text: String,
}

/// What happened to the demo message, for the result panel.
#[derive(Debug, Serialize)]
pub struct Outcome {
    pub target: String,
    pub sent: bool,
    pub payload: String,
    pub error: Option<String>,
}

pub async fn create() -> View {
    page(None, None)
}

pub async fn store(Valid(input): Valid<NotificationInput>) -> laravel::Result<View> {
    let recipient = DemoRecipient {
        route: input.to.clone(),
    };
    let payload = notifications::preview(&input.channel, &recipient, &input.text)?;

    let outcome = if notifications::is_configured(&input.channel) {
        let error = notifications::send(&input.channel, &recipient, &input.text)
            .await
            .err()
            .map(|error| error.to_string());

        Outcome {
            target: input.channel,
            sent: error.is_none(),
            payload,
            error,
        }
    } else {
        tracing::info!(channel = %input.channel, %payload, "demo notification not sent: the channel has no credentials");

        Outcome {
            target: input.channel,
            sent: false,
            payload,
            error: None,
        }
    };

    Ok(page(Some(outcome), None))
}

pub fn page(notification: Option<Outcome>, mail: Option<Outcome>) -> View {
    let channels: Vec<_> = CHANNELS
        .iter()
        .map(|channel| (*channel, notifications::is_configured(channel)))
        .collect();
    let mailers: Vec<_> = MAILERS
        .iter()
        .map(|mailer| (*mailer, crate::http::handlers::mails::is_configured(mailer)))
        .collect();

    view("notifications", data! { channels, mailers, notification, mail })
}

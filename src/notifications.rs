//! The demo notifications: one sent through one of the seven OzSuite messaging channels, and the Web Push test.

use laravel::notification;
use laravel::notification::{Receives, Selected};
use laravel_fcm::{Fcm, FcmConfig, FcmMessage, FcmNotification};
use laravel_iletimerkezi::{Iletimerkezi, IletimerkeziConfig, IletimerkeziMessage};
use laravel_mutlucell::{Mutlucell, MutlucellConfig, MutlucellMessage};
use laravel_netgsm::{Netgsm, NetgsmConfig, NetgsmMessage};
use laravel_telegram::{Telegram, TelegramConfig, TelegramMessage};
use laravel_twilio::{SmsMessage, Twilio, TwilioConfig, TwilioMessage};
use laravel_webpush::{WebPush, WebPushMessage};
use laravel_whatsapp::{Whatsapp, WhatsappConfig, WhatsappMessage};
use serde::Serialize;
use serde_json::json;

use crate::models::PushVisitor;

/// The channels the demo page offers, in the order of the select box.
pub const CHANNELS: &[&str] = &[
    "telegram",
    "whatsapp",
    "fcm",
    "twilio",
    "netgsm",
    "iletimerkezi",
    "mutlucell",
];

/// A recipient typed into the demo form: a chat id, a phone number or a device token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoRecipient {
    pub route: String,
}

macro_rules! receives {
    ($($channel:ty),*) => {
        $(impl Receives<$channel> for DemoRecipient {
            fn route(&self) -> Option<String> {
                Some(self.route.clone())
            }
        })*
    };
}

receives!(Telegram, Whatsapp, Twilio, Netgsm, Iletimerkezi, Mutlucell);

impl Receives<Fcm> for DemoRecipient {
    fn route(&self) -> Option<Vec<String>> {
        Some(vec![self.route.clone()])
    }
}

/// A chat message for Telegram or WhatsApp. The framework allows four channels per notification, so the demo
/// channels are split over [`ChatAlert`], [`PushAlert`] and [`SmsAlert`].
#[derive(Debug, Clone)]
pub struct ChatAlert {
    pub channel: String,
    pub text: String,
}

#[notification]
impl ChatAlert {
    #[via(Telegram)]
    fn telegram(&self, _recipient: &DemoRecipient) -> TelegramMessage {
        telegram_message(&self.text)
    }

    #[via(Whatsapp)]
    fn whatsapp(&self, _recipient: &DemoRecipient) -> WhatsappMessage {
        whatsapp_message(&self.text)
    }

    fn channels(&self, _recipient: &DemoRecipient, channels: &mut Selected<Self, DemoRecipient>) {
        if self.channel == "telegram" {
            channels.add(Telegram);
        } else {
            channels.add(Whatsapp);
        }
    }
}

/// A push notification to one device through Firebase Cloud Messaging.
#[derive(Debug, Clone)]
pub struct PushAlert {
    pub text: String,
}

#[notification]
impl PushAlert {
    #[via(Fcm)]
    fn fcm(&self, _recipient: &DemoRecipient) -> FcmMessage {
        fcm_message(&self.text)
    }
}

/// A text message through Twilio or one of the Turkish SMS providers.
#[derive(Debug, Clone)]
pub struct SmsAlert {
    pub channel: String,
    pub text: String,
}

#[notification]
impl SmsAlert {
    #[via(Twilio)]
    fn twilio(&self, _recipient: &DemoRecipient) -> TwilioMessage {
        twilio_message(&self.text)
    }

    #[via(Netgsm)]
    fn netgsm(&self, _recipient: &DemoRecipient) -> NetgsmMessage {
        NetgsmMessage::create(&self.text)
    }

    #[via(Iletimerkezi)]
    fn iletimerkezi(&self, _recipient: &DemoRecipient) -> IletimerkeziMessage {
        IletimerkeziMessage::create(&self.text).iys(false)
    }

    #[via(Mutlucell)]
    fn mutlucell(&self, _recipient: &DemoRecipient) -> MutlucellMessage {
        MutlucellMessage::create(&self.text)
    }

    fn channels(&self, _recipient: &DemoRecipient, channels: &mut Selected<Self, DemoRecipient>) {
        match self.channel.as_str() {
            "twilio" => {
                channels.add(Twilio);
            }
            "netgsm" => {
                channels.add(Netgsm);
            }
            "iletimerkezi" => {
                channels.add(Iletimerkezi);
            }
            _ => {
                channels.add(Mutlucell);
            }
        }
    }
}

fn telegram_message(text: &str) -> TelegramMessage {
    TelegramMessage::create(format!("<b>OzSuite demo</b>\n{text}"))
        .html()
        .button(
            "OzSuite packages",
            "https://github.com/ozkanozcan/laravel-rust-packages",
        )
}

fn whatsapp_message(text: &str) -> WhatsappMessage {
    WhatsappMessage::create(format!("*OzSuite demo*\n{text}")).preview(false)
}

fn twilio_message(text: &str) -> TwilioMessage {
    SmsMessage::create(format!("OzSuite demo: {text}")).into()
}

fn fcm_message(text: &str) -> FcmMessage {
    FcmMessage::create()
        .notification(FcmNotification::create("OzSuite demo", text))
        .data([("url", "/notifications")])
        .android(json!({ "notification": { "sound": "default" } }))
}

/// What the channel would send, as the JSON the channel serializes. For FCM that is the body of the HTTP v1 request.
pub fn preview(channel: &str, recipient: &DemoRecipient, text: &str) -> serde_json::Result<String> {
    let to = recipient.route.clone();

    match channel {
        "telegram" => pretty(&telegram_message(text).to(to)),
        "whatsapp" => pretty(&whatsapp_message(text).to(to)),
        "fcm" => pretty(&json!({ "message": fcm_message(text).token(to).payload() })),
        "twilio" => pretty(&twilio_message(text)),
        "netgsm" => pretty(&NetgsmMessage::create(text).to(to)),
        "iletimerkezi" => pretty(&IletimerkeziMessage::create(text).iys(false).to(to)),
        "mutlucell" => pretty(&MutlucellMessage::create(text).to(to)),
        _ => Ok(String::new()),
    }
}

/// Whether the credentials of a channel are set, so a real message can go out. Never on the public demo.
pub fn is_configured(channel: &str) -> bool {
    if crate::demo::is_public() {
        return false;
    }

    let config = laravel::config();

    match channel {
        "telegram" => !config.section::<TelegramConfig>().token.is_empty(),
        "whatsapp" => {
            let whatsapp = config.section::<WhatsappConfig>();
            !whatsapp.phone_number_id.is_empty() && !whatsapp.access_token.is_empty()
        }
        "fcm" => {
            let fcm = config.section::<FcmConfig>();
            fcm.credentials.as_deref().is_some_and(|path| !path.is_empty())
                || fcm.credentials_json.as_deref().is_some_and(|json| !json.is_empty())
        }
        "twilio" => {
            let twilio = config.section::<TwilioConfig>();
            !twilio.account_sid.is_empty() && (twilio.auth_token.is_some() || twilio.password.is_some())
        }
        "netgsm" => {
            let netgsm = config.section::<NetgsmConfig>();
            !netgsm.usercode.is_empty() && !netgsm.password.is_empty() && netgsm.header.is_some()
        }
        "iletimerkezi" => {
            let iletimerkezi = config.section::<IletimerkeziConfig>();
            !iletimerkezi.key.is_empty() && !iletimerkezi.hash.is_empty() && iletimerkezi.sender.is_some()
        }
        "mutlucell" => {
            let mutlucell = config.section::<MutlucellConfig>();
            !mutlucell.username.is_empty() && !mutlucell.password.is_empty()
        }
        _ => false,
    }
}

/// Sends the alert for real. Only called when [`is_configured`] says so.
pub async fn send(channel: &str, recipient: &DemoRecipient, text: &str) -> laravel::Result<()> {
    let (channel, text) = (channel.to_owned(), text.to_owned());

    match channel.as_str() {
        "telegram" | "whatsapp" => notification::to(recipient).send(ChatAlert { channel, text }).await,
        "fcm" => notification::to(recipient).send(PushAlert { text }).await,
        _ => notification::to(recipient).send(SmsAlert { channel, text }).await,
    }
}

fn pretty(message: &impl Serialize) -> serde_json::Result<String> {
    serde_json::to_string_pretty(message)
}

/// The test notification of the Web Push page: what the service worker shows.
#[derive(Debug, Clone)]
pub struct PushTest {
    pub text: String,
}

#[notification]
impl PushTest {
    #[via(WebPush)]
    fn webpush(&self, _visitor: &PushVisitor) -> WebPushMessage {
        WebPushMessage::create()
            .title("OzSuite demo")
            .body(self.text.clone())
            .icon("/favicon.ico")
            .tag("ozsuite-demo")
            .data(json!({ "url": "/web-push" }))
            .ttl(60)
    }
}

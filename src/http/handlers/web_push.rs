use laravel::http::Created;
use laravel::model::create;
use laravel::notification;
use laravel::prelude::*;
use laravel::view::View;
use laravel_webpush::{HasPushSubscriptions, Subscription, WebPushConfig};
use serde::Serialize;
use serde_json::json;

use crate::models::PushVisitor;
use crate::notifications::PushTest;

/// The session key that holds the id of the visitor's [`PushVisitor`] row.
pub const SESSION_KEY: &str = "web_push_visitor";

/// Whether the page can subscribe and send, for the view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Readiness {
    /// The VAPID keys are set.
    Ready,
    /// No VAPID keys: run `webpush:vapid`.
    Missing,
    /// The keys or the subject are set but unusable.
    Invalid,
    /// The public demo never talks to a push service.
    Public,
}

/// The state of the VAPID configuration.
#[derive(Debug, Clone, Serialize)]
pub struct Vapid {
    pub readiness: Readiness,
    pub public_key: Option<String>,
    pub error: Option<String>,
}

impl Vapid {
    pub fn is_ready(&self) -> bool {
        self.readiness == Readiness::Ready
    }
}

/// A stored subscription of the visitor, as the page lists it. The endpoint is a secret URL, so only its host shows.
#[derive(Debug, Serialize)]
pub struct StoredSubscription {
    pub service: String,
    pub added: String,
}

/// What the browser posts: the subscription's `toJSON()`.
#[laravel::input]
pub struct SubscriptionInput {
    #[validate(required, max_length(1024))]
    pub endpoint: String,
    pub keys: KeysInput,
}

#[laravel::input]
pub struct KeysInput {
    #[validate(required, max_length(256))]
    pub p256dh: String,
    #[validate(required, max_length(256))]
    pub auth: String,
}

#[laravel::input]
pub struct EndpointInput {
    #[validate(required, max_length(1024))]
    pub endpoint: String,
}

/// The state of the VAPID configuration: keys set and usable, missing, unusable, or off because of public mode.
pub fn vapid() -> Vapid {
    let config = laravel::config();
    let section = config.section::<WebPushConfig>();
    let state = |readiness, public_key, error| Vapid {
        readiness,
        public_key,
        error,
    };

    if crate::demo::is_public() {
        return state(Readiness::Public, None, None);
    }

    match section.client_config(&config.app.url, &config.app.base_path) {
        Err(error) => state(Readiness::Invalid, None, Some(error.to_string())),
        Ok(settings) if settings.vapid.is_none() => state(Readiness::Missing, None, None),
        Ok(_) => match section.vapid_keys(&config.app.base_path) {
            Ok(Some(keys)) => state(Readiness::Ready, Some(keys.public_key()), None),
            Ok(None) => state(Readiness::Missing, None, None),
            Err(error) => state(Readiness::Invalid, None, Some(error.to_string())),
        },
    }
}

pub async fn show(session: Session) -> laravel::Result<View> {
    let vapid = vapid();
    let subscriptions = match visitor(&session).await? {
        Some(visitor) => visitor
            .push_subscriptions()
            .await?
            .into_iter()
            .map(|record| StoredSubscription {
                service: Subscription::from_parts(record.endpoint.as_str(), None, None, None)
                    .map(|subscription| subscription.audience())
                    .unwrap_or_else(|_| "unknown".to_owned()),
                added: record.created_at.map(|at| at.to_string()).unwrap_or_default(),
            })
            .collect(),
        None => Vec::new(),
    };

    Ok(view("web-push", data! { vapid, subscriptions }))
}

/// Stores the subscription the browser posted for the visitor, or updates its keys when the endpoint is known.
pub async fn store(session: Session, request: Request) -> laravel::Result<Response> {
    if let Some(refusal) = refuse_unless_ready() {
        return Ok(refusal);
    }

    let input: SubscriptionInput = request.json()?;
    if let Err(error) =
        Subscription::from_parts(&input.endpoint, Some(&input.keys.p256dh), Some(&input.keys.auth), None)
    {
        return Ok(failure(StatusCode::UNPROCESSABLE_ENTITY, &error.to_string()));
    }

    let visitor = visitor_or_create(&session).await?;
    let known = visitor
        .push_subscriptions()
        .await?
        .iter()
        .any(|record| record.endpoint == input.endpoint.trim());

    visitor
        .update_push_subscription(&input.endpoint, Some(&input.keys.p256dh), Some(&input.keys.auth), None)
        .await?;

    let count = visitor.push_subscriptions().await?.len();
    let body = json!({
        "message": if known { "This browser was already subscribed: its keys were updated." } else { "This browser is subscribed." },
        "subscriptions": count,
    });

    Ok(if known {
        Json(body).into_response()
    } else {
        Created(body).into_response()
    })
}

/// Deletes the visitor's subscription with the posted endpoint.
pub async fn destroy(session: Session, request: Request) -> laravel::Result<Response> {
    let input: EndpointInput = request.json()?;

    let (deleted, count) = match visitor(&session).await? {
        Some(visitor) => {
            let deleted = visitor.delete_push_subscription(&input.endpoint).await?;

            (deleted, visitor.push_subscriptions().await?.len())
        }
        None => (0, 0),
    };

    Ok(Json(json!({
        "message": if deleted > 0 { "This browser is unsubscribed." } else { "No subscription with that endpoint was stored." },
        "deleted": deleted,
        "subscriptions": count,
    }))
    .into_response())
}

/// Sends the test notification to every subscription of the visitor, through the framework's notification system and
/// the `webpush` channel. A subscription the push service reports as gone is deleted by the channel.
pub async fn test(session: Session) -> laravel::Result<Response> {
    if let Some(refusal) = refuse_unless_ready() {
        return Ok(refusal);
    }

    let Some(visitor) = visitor(&session).await? else {
        return Ok(failure(StatusCode::CONFLICT, "Subscribe this browser first."));
    };
    let before = visitor.push_subscriptions().await?.len();
    if before == 0 {
        return Ok(failure(StatusCode::CONFLICT, "Subscribe this browser first."));
    }

    notification::to(&visitor)
        .send(PushTest {
            text: "This message was encrypted and sent by laravel-webpush.".to_owned(),
        })
        .await?;

    let after = visitor.push_subscriptions().await?.len();
    let removed = before - after;
    let message = if removed == 0 {
        format!("Sent to {before} subscription(s). The notification should show up in a moment.")
    } else {
        format!("Sent to {before} subscription(s); {removed} had expired and was removed.")
    };

    Ok(Json(json!({ "message": message, "sent": before, "removed": removed, "subscriptions": after })).into_response())
}

async fn visitor(session: &Session) -> laravel::Result<Option<PushVisitor>> {
    match session.get::<i64>(SESSION_KEY) {
        Some(id) => PushVisitor::find(id).await,
        None => Ok(None),
    }
}

async fn visitor_or_create(session: &Session) -> laravel::Result<PushVisitor> {
    if let Some(visitor) = visitor(session).await? {
        return Ok(visitor);
    }

    let visitor = create!(PushVisitor {}).await?;
    session.put(SESSION_KEY, visitor.id);

    Ok(visitor)
}

/// A `403` when the keys are missing or the demo is public, so no request reaches a push service.
fn refuse_unless_ready() -> Option<Response> {
    let vapid = vapid();

    (!vapid.is_ready()).then(|| {
        let message = match vapid.readiness {
            Readiness::Public => "Web Push is disabled on the public demo.",
            Readiness::Invalid => "The VAPID keys are set but unusable.",
            _ => "No VAPID keys are set: run `webpush:vapid`.",
        };

        failure(StatusCode::FORBIDDEN, message)
    })
}

fn failure(status: StatusCode, message: &str) -> Response {
    Json(json!({ "message": message })).with_status(status)
}

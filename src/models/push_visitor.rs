use laravel::model::model;
use laravel::notification::Receives;
use laravel::time::Timestamp;
use laravel_webpush::{HasPushSubscriptions, WebPush, WebPushRoute};
use serde::Deserialize;

/// The notifiable of the Web Push demo. The demo has no login, so every browser session that subscribes gets one
/// row, and the push subscriptions are stored against it: a test notification then reaches only the browsers of the
/// visitor who asked for it.
#[model]
#[derive(Deserialize)]
pub struct PushVisitor {
    pub id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl HasPushSubscriptions for PushVisitor {}

impl Receives<WebPush> for PushVisitor {
    fn route(&self) -> Option<WebPushRoute> {
        self.push_route()
    }
}

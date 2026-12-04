use laravel::model::model;
use laravel::time::Timestamp;
use laravel_bouncer::{AsEntity, Entity};
use laravel_laratrust::Subject;
use laravel_revisionable::Revisionable;
use serde::Deserialize;

/// A demo user: the author of posts and the subject of the roles and abilities on the access page. The demo has no
/// login, so there is no password column.
#[model]
#[derive(Deserialize)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub google2fa_secret: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// The user as a Laratrust subject (`user_type` "users").
    pub fn subject(&self) -> Subject {
        Subject::user(self.id)
    }
}

impl AsEntity for User {
    fn to_entity(&self) -> Entity {
        Entity::new("users", self.id)
    }
}

/// The post history shows the author's name for `user_id`.
impl Revisionable for User {
    fn identifiable_name(&self) -> String {
        self.name.clone()
    }
}

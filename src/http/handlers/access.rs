use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidationError;
use laravel::view::View;
use laravel_bouncer::{Bouncer, Entity};
use laravel_google2fa::TwoFactorSession;
use laravel_laratrust::integration::DbLaratrust;
use serde::Serialize;

use crate::models::{Post, User};

/// The demo user who sets up two-factor authentication on the page.
pub const TWO_FACTOR_USER: &str = "ada@example.com";

/// A row of an allowed / denied matrix.
#[derive(Debug, Serialize)]
pub struct MatrixRow {
    pub user: String,
    pub roles: Vec<String>,
    pub answers: Vec<bool>,
}

#[derive(Debug, Serialize)]
pub struct TwoFactorState {
    pub holder: String,
    pub secret: Option<String>,
    pub qr_code: Option<String>,
    pub otpauth_url: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct OneTimePassword {
    #[validate(required, max_length(10))]
    pub code: String,
}

/// The outcome of checking a code.
#[derive(Debug, Serialize)]
pub struct Verification {
    pub code: String,
    pub valid: bool,
}

pub async fn show(
    bouncer: Inject<Bouncer>,
    laratrust: Inject<DbLaratrust>,
    two_factor: Inject<TwoFactorSession>,
) -> laravel::Result<View> {
    page(&bouncer, &laratrust, &two_factor, None).await
}

/// Generates a new secret for the demo user and stores it on the user (`google2fa_secret`).
pub async fn enable_two_factor(two_factor: Inject<TwoFactorSession>) -> laravel::Result<Redirect> {
    let mut user = two_factor_user().await?;
    let secret = two_factor.google2fa().generate_secret_key()?;

    update!(user {
        google2fa_secret: secret
    })
    .await?;

    Ok(Redirect::to("/access#two-factor").with("status", "A new secret was generated. Scan the QR code."))
}

/// Checks a code against the stored secret, as the confirmation step of an enrolment does.
pub async fn verify_two_factor(
    bouncer: Inject<Bouncer>,
    laratrust: Inject<DbLaratrust>,
    two_factor: Inject<TwoFactorSession>,
    request: Request,
) -> laravel::Result<Response> {
    let input = match request.validate::<OneTimePassword>().await {
        Ok(input) => input,
        Err(ValidationError::Invalid(errors)) => {
            return Ok(page(&bouncer, &laratrust, &two_factor, None)
                .await?
                .with_errors(errors)
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .into_response());
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    };
    let user = two_factor_user().await?;
    let Some(secret) = user.google2fa_secret.as_deref() else {
        return Ok(page(&bouncer, &laratrust, &two_factor, None).await?.into_response());
    };

    let code: String = input
        .code
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let valid = two_factor.verify_google2fa(&request, secret, &code).unwrap_or(false);
    if valid {
        two_factor.login(&request)?;
    }

    Ok(
        page(&bouncer, &laratrust, &two_factor, Some(Verification { code, valid }))
            .await?
            .into_response(),
    )
}

async fn page(
    bouncer: &Bouncer,
    laratrust: &DbLaratrust,
    two_factor: &TwoFactorSession,
    verification: Option<Verification>,
) -> laravel::Result<View> {
    let users = User::query().order_by(User::id.asc()).get().await?;

    // Cem's first post, with its owner as an attribute, for Bouncer's "edit own posts" rule.
    let cem = users.iter().find(|user| user.email == "cem@example.com");
    let owned_post = match cem {
        Some(cem) => Post::query()
            .filter(Post::user_id.eq(cem.id))
            .order_by(Post::id.asc())
            .first()
            .await?
            .map(|post| Entity::new("posts", post.id).with("user_id", cem.id)),
        None => None,
    };

    let bouncer_columns = vec![
        "view posts",
        "edit posts",
        "edit Cem's post",
        "delete posts",
        "ban users",
    ];
    let mut bouncer_rows = Vec::new();
    for user in &users {
        let posts = Entity::class("posts");
        let own = owned_post.clone().unwrap_or_else(|| Entity::new("posts", 0));
        let answers = vec![
            bouncer.can(user, "view", posts.clone()).await?,
            bouncer.can(user, "edit", posts.clone()).await?,
            bouncer.can(user, "edit", own).await?,
            bouncer.can(user, "delete", posts).await?,
            bouncer.can(user, "ban-users", ()).await?,
        ];

        bouncer_rows.push(MatrixRow {
            user: user.name.clone(),
            roles: bouncer.roles_of(user).await?,
            answers,
        });
    }

    let laratrust_columns = vec![
        "role admin",
        "role editor",
        "editor in team blog",
        "posts.edit",
        "posts.delete",
        "posts.*",
    ];
    let mut laratrust_rows = Vec::new();
    for user in &users {
        let handle = laratrust.user(user.subject());
        let team = handle.in_team("blog");
        let answers = vec![
            handle.has_role("admin").await?,
            handle.has_role("editor").await?,
            team.has_role("editor").await?,
            handle.is_able_to("posts.edit").await?,
            handle.is_able_to("posts.delete").await?,
            handle.is_able_to("posts.*").await?,
        ];

        laratrust_rows.push(MatrixRow {
            user: user.name.clone(),
            roles: handle.roles().await?,
            answers,
        });
    }

    let two_factor_state = two_factor_state(two_factor).await?;

    Ok(view(
        "access",
        data! {
            bouncer_columns,
            bouncer_rows,
            laratrust_columns,
            laratrust_rows,
            two_factor => two_factor_state,
            verification,
        },
    ))
}

async fn two_factor_state(two_factor: &TwoFactorSession) -> laravel::Result<TwoFactorState> {
    let user = two_factor_user().await?;
    let holder = user.email.clone();

    Ok(match user.google2fa_secret {
        Some(secret) => TwoFactorState {
            qr_code: Some(two_factor.qr_code_inline(&holder, &secret)?),
            otpauth_url: Some(two_factor.qr_code_url(&holder, &secret)),
            secret: Some(secret),
            holder,
        },
        None => TwoFactorState {
            holder,
            secret: None,
            qr_code: None,
            otpauth_url: None,
        },
    })
}

async fn two_factor_user() -> laravel::Result<User> {
    User::query()
        .filter(User::email.eq(TWO_FACTOR_USER))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404).context("Run `cargo run -- db:seed` to create the demo users."))
}

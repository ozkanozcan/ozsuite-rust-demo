mod support;

use app::models::User;
use laravel::testing::prelude::*;
use laravel_bouncer::{Bouncer, Entity};
use laravel_google2fa::Google2Fa;
use laravel_laratrust::integration::DbLaratrust;

async fn user(email: &str) -> User {
    User::query()
        .filter(User::email.eq(email))
        .first()
        .await
        .unwrap()
        .expect("the seeded user")
}

#[laravel::test(app = support::seeded_app)]
async fn bouncer_follows_roles_ownership_and_forbids(app: Application) -> laravel::Result<()> {
    let bouncer = app.resolve::<Bouncer>().await;
    let (ada, baris, cem) = (
        user("ada@example.com").await,
        user("baris@example.com").await,
        user("cem@example.com").await,
    );
    let posts = Entity::class("posts");

    assert!(bouncer.can(&ada, "ban-users", ()).await?);
    assert!(bouncer.can(&baris, "edit", posts.clone()).await?);
    assert!(!bouncer.can(&baris, "delete", posts.clone()).await?);
    assert!(!bouncer.can(&cem, "edit", posts.clone()).await?);
    assert!(
        bouncer
            .can(&cem, "edit", Entity::new("posts", 3).with("user_id", cem.id))
            .await?
    );
    assert!(
        !bouncer
            .can(&cem, "edit", Entity::new("posts", 1).with("user_id", ada.id))
            .await?
    );
    assert!(!bouncer.can(&cem, "delete", posts).await?);

    // The four tables carry the prefix, so they do not clash with Laratrust's.
    app.assert_database_has("bouncer_roles", serde_json::json!({ "name": "admin" }))
        .await;

    Ok(())
}

#[laravel::test(app = support::seeded_app)]
async fn laratrust_checks_roles_permissions_and_teams(app: Application) -> laravel::Result<()> {
    let laratrust = app.resolve::<DbLaratrust>().await;
    let (ada, baris, cem) = (
        user("ada@example.com").await,
        user("baris@example.com").await,
        user("cem@example.com").await,
    );

    assert!(laratrust.user(ada.subject()).is_able_to("posts.delete").await?);
    assert!(laratrust.user(baris.subject()).is_able_to("posts.*").await?);
    assert!(!laratrust.user(baris.subject()).is_able_to("posts.delete").await?);
    assert!(
        !laratrust
            .user(baris.subject())
            .in_team("blog")
            .has_role("editor")
            .await?
    );
    assert!(laratrust.user(cem.subject()).in_team("blog").has_role("editor").await?);
    assert!(!laratrust.user(cem.subject()).has_role("editor").await?);

    Ok(())
}

#[laravel::test(app = support::seeded_app)]
async fn the_page_shows_both_matrices(app: Application) {
    app.get("/access")
        .await
        .assert_ok()
        .assert_see("laravel-bouncer")
        .assert_see("laravel-laratrust")
        .assert_see("edit Cem's post")
        .assert_see_html(r#"<span class="allowed">allowed</span>"#)
        .assert_see_html(r#"<span class="denied">denied</span>"#)
        .assert_see("Generate a secret");
}

#[laravel::test(app = support::seeded_app)]
async fn two_factor_setup_generates_a_secret_and_verifies_codes(app: Application) {
    app.post("/access/two-factor")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("A new secret was generated")
        .assert_see_html(r#"src="data:image/svg+xml;base64,"#)
        .assert_see("otpauth://totp/OzSuite%20demo:ada%40example.com");

    let secret = user("ada@example.com")
        .await
        .google2fa_secret
        .expect("the secret is stored on the user");
    let code = Google2Fa::new().get_current_otp(&secret).unwrap();

    app.post("/access/two-factor/verify")
        .form([("code", code.as_str())])
        .await
        .assert_ok()
        .assert_see(&format!("The code {code} is valid."));

    app.post("/access/two-factor/verify")
        .form([("code", "000000")])
        .await
        .assert_ok()
        .assert_see("is not valid for this secret");

    app.post("/access/two-factor/verify")
        .form([("code", "")])
        .await
        .assert_unprocessable();
}

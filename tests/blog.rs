mod support;

use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_sqids::EncodedModel;

#[laravel::test]
async fn turkish_titles_get_ascii_slugs(_app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Çalışma Şekli",
        body: "<p>x</p>"
    })
    .await?;
    let second = create!(Post {
        title: "Çalışma Şekli",
        body: "<p>y</p>"
    })
    .await?;

    assert_eq!(post.slug, "calisma-sekli");
    assert_eq!(second.slug, "calisma-sekli-2");

    Ok(())
}

#[laravel::test]
async fn sqids_round_trip(_app: Application) -> laravel::Result<()> {
    let id = laravel_sqids::encode_id(42).await?;

    assert_eq!(laravel_sqids::decode_id(&id).await?, Some(42));
    assert_eq!(laravel_sqids::decode_id("not-a-sqid").await?, None);

    Ok(())
}

#[laravel::test]
async fn posts_are_found_by_their_sqid(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "İstanbul'da Çarşı",
        body: "<p>Merhaba</p><script>alert(1)</script>"
    })
    .await?;
    let sqid = post.encoded_id().await?;

    app.get(format!("/posts/{sqid}"))
        .await
        .assert_ok()
        .assert_see("İstanbul'da Çarşı")
        .assert_see("istanbulda-carsi")
        .assert_dont_see_html("<script>alert(1)</script>")
        .assert_see_html(r#""@type":"BreadcrumbList""#);

    app.get(format!("/posts/{}", post.id)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_hashids_example_matches_php(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Hashids",
        body: "<p>x</p>"
    })
    .await?;

    app.get(format!("/posts/{}", post.encoded_id().await?))
        .await
        .assert_ok()
        .assert_see("laHquq");

    Ok(())
}

#[laravel::test]
async fn new_posts_are_purified_before_they_are_stored(app: Application) -> laravel::Result<()> {
    app.post("/posts")
        .form([
            ("title", "Güzel Günler"),
            ("body", r#"<p onclick="x()">Hi</p><script>alert(1)</script>"#),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Post published.")
        .assert_see("guzel-gunler");

    let post = Post::query()
        .filter(Post::slug.eq("guzel-gunler"))
        .first()
        .await?
        .expect("the post was stored");

    assert_eq!(post.body, "<p>Hi</p>");

    Ok(())
}

#[laravel::test]
async fn slug_urls_redirect_to_the_canonical_url(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Çalışma Şekli",
        body: "<p>x</p>"
    })
    .await?;

    app.get("/blog/calisma-sekli")
        .await
        .assert_moved_permanently()
        .assert_redirect_contains(&format!("/posts/{}", post.encoded_id().await?));

    app.get("/blog/nothing-here").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = support::seeded_app)]
async fn the_old_post_url_redirects_with_301(app: Application) {
    app.get("/old-post")
        .await
        .assert_moved_permanently()
        .assert_redirect_contains("/posts/");
}

#[laravel::test(app = support::seeded_app)]
async fn missing_urls_are_logged_and_listed(app: Application) {
    app.get("/a-page-that-never-existed").await.assert_not_found();

    app.get("/admin/redirects")
        .await
        .assert_ok()
        .assert_see("/old-post")
        .assert_see("/a-page-that-never-existed");
}

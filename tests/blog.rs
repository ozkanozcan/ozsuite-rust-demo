mod support;

use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_fastexcel::{FastExcel, Input};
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

#[laravel::test(app = support::seeded_app)]
async fn the_list_is_filtered_by_the_query_string(app: Application) {
    app.get("/posts?title=Kargo")
        .await
        .assert_ok()
        .assert_see("Kargo takibi: not 1")
        .assert_dont_see("Çalışma Şekli");

    let cem = app::models::User::query()
        .filter(app::models::User::email.eq("cem@example.com"))
        .first()
        .await
        .unwrap()
        .unwrap();

    app.get(format!("/posts?author_id={}&title=%C4%9E%C3%BCzel", cem.id))
        .await
        .assert_ok()
        .assert_see("Ğüzel Günler, Işıklı Yollar")
        .assert_see("1 posts, page 1 of 1.");
}

#[laravel::test(app = support::seeded_app)]
async fn columns_sort_with_links_that_toggle_the_direction(app: Application) {
    let ascending = app.get("/posts?sort=title&direction=asc").await;
    ascending
        .assert_ok()
        .assert_see_html("sort=title&amp;direction=desc")
        .assert_see_html(r#"<i class="fa fa-sort-asc"></i>"#);

    let text = ascending.text();
    assert!(text.find("GraphQL sorguları").unwrap() < text.find("Önbellek ayarları").unwrap_or(usize::MAX));

    app.get("/posts?sort=author.name&direction=desc").await.assert_ok();
    app.get("/posts?sort=nope.name&direction=asc").await.assert_status(400);
}

#[laravel::test]
async fn the_cached_list_is_flushed_when_a_post_changes(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Önbellek",
        body: "<p>x</p>"
    })
    .await?;

    app.get("/posts").await.assert_ok().assert_see("Önbellek");

    // A raw update dispatches no model event, so the cached page still shows the old title.
    laravel::db::table("posts")
        .filter(laravel::db::col("id").eq(post.id))
        .update(laravel::db::values! { "title": "Sessiz" })
        .await?;
    app.get("/posts").await.assert_see("Önbellek").assert_dont_see("Sessiz");

    // An update through the model flushes the Post tag.
    app.post(format!("/posts/{}", post.encoded_id().await?))
        .form([("title", "Yeni başlık"), ("body", "<p>y</p>")])
        .await
        .assert_redirect();
    app.get("/posts").await.assert_see("Yeni başlık");

    Ok(())
}

#[laravel::test(app = support::seeded_app)]
async fn edits_are_recorded_in_the_history_with_the_editor(app: Application) -> laravel::Result<()> {
    let post = Post::query().order_by(Post::id.asc()).first().await?.unwrap();
    let sqid = post.encoded_id().await?;
    let baris = app::models::User::query()
        .filter(app::models::User::email.eq("baris@example.com"))
        .first()
        .await?
        .unwrap();

    app.get(format!("/posts/{sqid}/edit"))
        .await
        .assert_ok()
        .assert_see("Edit as");

    app.post(format!("/posts/{sqid}"))
        .form([
            ("title", "Çalışma Şekli, ikinci baskı"),
            ("body", "<p>Yeni gövde</p><script>x()</script>"),
            ("editor", &baris.id.to_string()),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Changes saved and recorded in the history.")
        .assert_see("Barış Manço")
        .assert_see("Çalışma Şekli, ikinci baskı")
        .assert_dont_see_html("<script>x()</script>");

    let revisions = laravel_revisionable::Revision::query().get().await?;
    assert_eq!(revisions.len(), 2);
    assert!(revisions.iter().all(|revision| revision.user_id == Some(baris.id)));

    Ok(())
}

#[laravel::test]
async fn the_flash_message_shows_after_creating_a_post(app: Application) {
    // The message is shown on the next page and not on the one after it.
    let page = app
        .post("/posts")
        .form([("title", "Flash one"), ("body", "<p>x</p>")])
        .follow_redirects()
        .await;
    page.assert_ok()
        .assert_see_html(r#"<div class="alert alert-success" role="alert">Post published.</div>"#);

    let url = format!(
        "/posts/{}",
        Post::query()
            .first()
            .await
            .unwrap()
            .unwrap()
            .encoded_id()
            .await
            .unwrap()
    );
    app.get(url).await.assert_ok().assert_dont_see("Post published.");
}

#[laravel::test]
async fn the_flash_message_shows_after_updating_a_post(app: Application) -> laravel::Result<()> {
    let post = create!(Post {
        title: "Before",
        body: "<p>x</p>"
    })
    .await?;

    app.post(format!("/posts/{}", post.encoded_id().await?))
        .form([("title", "After"), ("body", "<p>y</p>")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see_html(
            r#"<div class="alert alert-success" role="alert">Changes saved and recorded in the history.</div>"#,
        );

    Ok(())
}

#[laravel::test(app = support::seeded_app)]
async fn both_exports_answer_with_the_right_content_type(app: Application) {
    app.get("/posts/export.xlsx")
        .await
        .assert_ok()
        .assert_header(
            "content-type",
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        )
        .assert_header_contains("content-disposition", "posts.xlsx");

    app.get("/posts/export.csv")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/csv")
        .assert_header_contains("content-disposition", "posts.csv");
}

#[laravel::test(app = support::seeded_app)]
async fn the_xlsx_export_holds_the_seeded_posts(app: Application) -> laravel::Result<()> {
    let response = app.get("/posts/export.xlsx").await;
    response.assert_ok();

    let rows = FastExcel::new().import(Input::bytes(response.bytes().to_vec()))?;
    let titles: Vec<String> = rows.iter().map(|row| row.string("Title")).collect();

    assert_eq!(rows.len(), Post::query().count().await? as usize);
    assert!(titles.iter().any(|title| title == "Çalışma Şekli"));
    assert!(rows.iter().all(|row| row.string("URL").starts_with("/posts/")));

    Ok(())
}

#[laravel::test(app = support::seeded_app)]
async fn the_exports_follow_the_filters_of_the_query_string(app: Application) -> laravel::Result<()> {
    let response = app.get("/posts/export.csv?title=Kargo").await;
    response.assert_ok();

    let rows = FastExcel::new().import(Input::bytes(response.bytes().to_vec()))?;
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|row| row.string("Title").contains("Kargo")));

    app.get("/posts/export.csv?sort=nope.name&direction=asc")
        .await
        .assert_status(400);

    // The index links to the downloads with the same query string, without the page.
    app.get("/posts?title=Kargo&page=1")
        .await
        .assert_see_html(r#"href="/posts/export.xlsx?title=Kargo""#);

    Ok(())
}

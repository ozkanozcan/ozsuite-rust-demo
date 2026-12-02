use laravel::model::create;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::view::View;
use laravel_breadcrumbs::{Breadcrumbs, HtmlOptions, Params as CrumbParams, Style};
use laravel_hashids::{ConnectionConfig, HashidsManager, ManagerConfig};
use laravel_purifier::Purifier;
use laravel_sqids::{Encoded, EncodedModel};
use serde::Serialize;

use crate::models::Post;

/// The salt of the hashids.org example, so the ids match PHP's `new Hashids('this is my salt')`.
pub const PHP_EXAMPLE_SALT: &str = "this is my salt";

#[laravel::input]
#[validate(anyone)]
pub struct NewPost {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(required, max_length(20000))]
    pub body: String,
}

/// A post with the encoded id its links use.
#[derive(Debug, Serialize)]
pub struct PostLink {
    pub title: String,
    pub slug: String,
    pub sqid: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct Ids {
    pub numeric: i64,
    pub sqid: String,
    pub hashid: String,
    pub php_example: String,
}

pub async fn index() -> laravel::Result<View> {
    let mut links = Vec::new();

    for post in Post::query().order_by(Post::id.desc()).get().await? {
        links.push(link(&post).await?);
    }

    Ok(view("posts.index", data! { posts => links }))
}

pub async fn create() -> View {
    view("posts.create", ())
}

pub async fn store(purifier: Inject<Purifier>, Valid(input): Valid<NewPost>) -> laravel::Result<Redirect> {
    let body = purifier.clean_with(&input.body, "blog")?;
    let post = create!(Post {
        title: input.title,
        body
    })
    .await?;

    Ok(Redirect::to(link(&post).await?.url).with("status", "Post published."))
}

pub async fn show(breadcrumbs: Inject<Breadcrumbs>, Bound(post): Bound<Encoded<Post>>) -> laravel::Result<View> {
    let trail = breadcrumbs.generate("post", &CrumbParams::new().with("title", &post.title))?;
    let base_url = laravel::url::to("");
    let ids = ids(&post).await?;
    let post = post.into_inner();

    Ok(view("posts.show", data! { post, ids })
        .with_html(
            "page_breadcrumbs",
            laravel::view::Html::raw(trail.html(&HtmlOptions::new(Style::Bootstrap5))),
        )
        .with_html(
            "page_breadcrumbs_json_ld",
            laravel::view::Html::raw(trail.json_ld_script(Some(&base_url))),
        ))
}

pub async fn link(post: &Post) -> laravel::Result<PostLink> {
    let sqid = post.encoded_id().await?;

    Ok(PostLink {
        title: post.title.clone(),
        slug: post.slug.clone(),
        url: format!("/posts/{sqid}"),
        sqid,
    })
}

async fn ids(post: &Post) -> laravel::Result<Ids> {
    let hashids = laravel::resolve::<HashidsManager>().await?;
    let php = HashidsManager::new(ManagerConfig::single(ConnectionConfig::new().salt(PHP_EXAMPLE_SALT)))?;

    Ok(Ids {
        numeric: post.id,
        sqid: post.encoded_id().await?,
        hashid: hashids.encode_one(post.id.unsigned_abs()),
        php_example: php.encode(&[1, 2, 3]),
    })
}

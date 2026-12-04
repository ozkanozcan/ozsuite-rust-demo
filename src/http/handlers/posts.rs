use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::view::View;
use laravel_breadcrumbs::{Breadcrumbs, HtmlOptions, Params as CrumbParams, Style};
use laravel_column_sortable::{DefaultSort, Direction, SortableQuery};
use laravel_hashids::{ConnectionConfig, HashidsManager, ManagerConfig};
use laravel_model_filter::{Filterable, Input};
use laravel_purifier::Purifier;
use laravel_query_cache::CacheQuery;
use laravel_revisionable::{Revisionable, with_user};
use laravel_sqids::{Encoded, EncodedModel};
use serde::Serialize;

use crate::demo;
use crate::models::{Post, User};

/// The salt of the hashids.org example, so the ids match PHP's `new Hashids('this is my salt')`.
pub const PHP_EXAMPLE_SALT: &str = "this is my salt";

/// Posts per page of the blog list.
pub const PER_PAGE: u64 = 15;

#[laravel::input]
#[validate(anyone)]
pub struct NewPost {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(required, max_length(20000))]
    pub body: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct PostChanges {
    #[validate(required, max_length(200))]
    pub title: String,
    #[validate(required, max_length(20000))]
    pub body: String,
    /// The demo user the change is recorded for, as the history's "who".
    pub editor: Option<i64>,
}

/// The filters of the blog list, from the query string. laravel-model-filter maps each key to a method.
#[laravel::query]
#[derive(Serialize)]
pub struct BlogFilters {
    pub title: Option<String>,
    pub author_id: Option<String>,
    pub created_after: Option<String>,
}

/// A post with the encoded id its links use.
#[derive(Debug, Serialize)]
pub struct PostLink {
    pub title: String,
    pub slug: String,
    pub sqid: String,
    pub url: String,
    pub author: Option<String>,
    pub created: String,
}

#[derive(Debug, Serialize)]
pub struct Ids {
    pub numeric: i64,
    pub sqid: String,
    pub hashid: String,
    pub php_example: String,
}

/// One entry of a post's history.
#[derive(Debug, Serialize)]
pub struct HistoryEntry {
    pub field: String,
    pub old: String,
    pub new: String,
    pub by: String,
    pub at: String,
}

/// The blog list: filtered by laravel-model-filter, sorted by laravel-column-sortable and cached by
/// laravel-query-cache. The cache is flushed whenever a post is created, updated or deleted.
pub async fn index(Query(filters): Query<BlogFilters>, request: Request) -> laravel::Result<View> {
    let input = Input::from([
        ("title", filters.title.clone().unwrap_or_default()),
        ("author_id", filters.author_id.clone().unwrap_or_default()),
        ("created_after", filters.created_after.clone().unwrap_or_default()),
    ]);

    // A `sort` the model does not accept (`?sort=nope.name`) comes from the visitor: answer 400.
    let query = Post::filter(input)
        .into_query()
        .sortable_default(&request, DefaultSort::new("created_at", Direction::Desc))
        .map_err(|error| laravel::Error::new(400, error))?;

    let page: Paginator<Post> = query.cached().paginate(PER_PAGE).await?.with_query_string();
    let authors = authors().await?;

    let mut posts = Vec::new();
    for post in page.items() {
        posts.push(link_with_author(post, &authors).await?);
    }

    let authors: Vec<_> = User::query()
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect();

    Ok(view("posts.index", data! { posts, page, authors, filters }))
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

    let mut status = "Post published.".to_owned();
    if demo::is_public() && demo::prune_posts().await? > 0 {
        status.push_str(&format!(
            " The public demo keeps the newest {} visitor posts, so the oldest was removed.",
            demo::MAX_VISITOR_POSTS
        ));
    }

    Ok(Redirect::to(link(&post).await?.url).with("status", status))
}

pub async fn show(breadcrumbs: Inject<Breadcrumbs>, Bound(post): Bound<Encoded<Post>>) -> laravel::Result<View> {
    let trail = breadcrumbs.generate("post", &CrumbParams::new().with("title", &post.title))?;
    let base_url = laravel::url::to("");
    let ids = ids(&post).await?;
    let history = history(&post).await?;
    let sqid = ids.sqid.clone();
    let post = post.into_inner();

    Ok(view("posts.show", data! { post, ids, sqid, history })
        .with_html(
            "page_breadcrumbs",
            laravel::view::Html::raw(trail.html(&HtmlOptions::new(Style::Bootstrap5))),
        )
        .with_html(
            "page_breadcrumbs_json_ld",
            laravel::view::Html::raw(trail.json_ld_script(Some(&base_url))),
        ))
}

pub async fn edit(Bound(post): Bound<Encoded<Post>>) -> laravel::Result<View> {
    let sqid = post.encoded_id().await?;
    let users = User::query().order_by(User::id.asc()).get().await?;
    let post = post.into_inner();

    Ok(view("posts.edit", data! { post, sqid, users }))
}

/// Saves an edit. laravel-revisionable records every changed column, with the chosen demo user as the editor.
pub async fn update(
    purifier: Inject<Purifier>,
    Bound(post): Bound<Encoded<Post>>,
    Valid(input): Valid<PostChanges>,
) -> laravel::Result<Redirect> {
    let body = purifier.clean_with(&input.body, "blog")?;
    let mut post = post.into_inner();

    with_user(input.editor, async {
        update!(post {
            title: input.title,
            body
        })
        .await
    })
    .await?;

    if demo::is_public() {
        demo::prune_posts().await?;
    }

    Ok(Redirect::to(link(&post).await?.url).with("status", "Changes saved and recorded in the history."))
}

pub async fn link(post: &Post) -> laravel::Result<PostLink> {
    link_with_author(post, &HashMap::new()).await
}

async fn link_with_author(post: &Post, authors: &HashMap<i64, String>) -> laravel::Result<PostLink> {
    let sqid = post.encoded_id().await?;

    Ok(PostLink {
        title: post.title.clone(),
        slug: post.slug.clone(),
        url: format!("/posts/{sqid}"),
        sqid,
        author: post.user_id.and_then(|id| authors.get(&id).cloned()),
        created: post.created_at.strftime("%Y-%m-%d").to_string(),
    })
}

async fn authors() -> laravel::Result<HashMap<i64, String>> {
    Ok(User::query()
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect())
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

/// The post's revisions, newest first, as laravel-revisionable displays them.
async fn history(post: &Post) -> laravel::Result<Vec<HistoryEntry>> {
    let mut entries = Vec::new();

    for revision in post
        .revision_history()?
        .order_by(laravel_revisionable::Revision::id.desc())
        .limit(20)
        .get()
        .await?
    {
        let by = revision
            .user_responsible(User::query())
            .await?
            .map_or_else(|| "someone".to_owned(), |user| user.name);

        entries.push(HistoryEntry {
            field: revision.field_name::<Post>(),
            old: shorten(&revision.display_old_value::<Post>().await.unwrap_or_default()),
            new: shorten(&revision.display_new_value::<Post>().await.unwrap_or_default()),
            by,
            at: revision
                .created_at
                .map(|at| at.strftime("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_default(),
        });
    }

    Ok(entries)
}

/// At most 120 characters of a stored value, for the history table.
fn shorten(value: &str) -> String {
    match value.char_indices().nth(120) {
        Some((end, _)) => format!("{}...", &value[..end]),
        None => value.to_owned(),
    }
}

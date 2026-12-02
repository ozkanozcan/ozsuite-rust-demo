use laravel::prelude::*;
use laravel_slug::HasSlug;

use crate::http::handlers::posts;
use crate::models::Post;

/// Old style slug URLs answer with a permanent redirect to the canonical, Sqids-encoded URL.
pub async fn show(Params(slug): Params<String>) -> laravel::Result<Redirect> {
    let post = Post::find_by_slug_or_fail(&slug).await?;

    Ok(Redirect::to(posts::link(&post).await?.url).permanent())
}

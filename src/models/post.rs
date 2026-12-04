use laravel::db::Builder;
use laravel::model::{Changes, Column, Draft, Hooks, model};
use laravel::time::Timestamp;
use laravel_column_sortable::integration::relations;
use laravel_column_sortable::{Sortable, SortableSpec};
use laravel_model_filter::{Filterable, ModelFilter};
use laravel_query_cache::{CacheFor, QueryCacheable};
use laravel_revisionable::{Related, RevisionOptions, Revisionable};
use laravel_slug::{HasSlug, SlugSettings, Source};
use laravel_sqids::EncodedModel;
use serde::Deserialize;

use crate::models::User;

#[model(hooks)]
#[derive(Deserialize)]
pub struct Post {
    pub id: i64,
    pub title: String,
    #[default]
    pub slug: String,
    pub body: String,
    pub user_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl HasSlug for Post {
    fn slug_column() -> Column<Self, String> {
        Post::slug
    }

    fn set_slug(&mut self, slug: String) {
        self.slug = slug;
    }

    fn slug_query() -> Builder<Self> {
        Post::query()
    }

    fn slug_sources() -> Vec<Source<Self>> {
        vec![Source::column(Post::title)]
    }

    fn slug_settings() -> SlugSettings {
        SlugSettings::from_config()
            .locale(laravel_slug::Locale::Turkish)
            .max_length(80)
    }
}

impl Hooks for Post {
    async fn creating(draft: &mut Draft<Self>) -> laravel::Result<()> {
        laravel_slug::creating(draft).await
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        laravel_slug::updating(self, changes).await
    }
}

impl EncodedModel for Post {
    const PARAMETER: &'static str = "post";

    fn id(&self) -> u64 {
        self.id.unsigned_abs()
    }

    async fn find_by_id(id: u64) -> laravel::Result<Option<Self>> {
        let Ok(id) = i64::try_from(id) else {
            return Ok(None);
        };

        Post::find(id).await
    }
}

/// `?sort=title&direction=desc` and `?sort=author.name` on the blog list (laravel-column-sortable).
impl Sortable for Post {
    fn sortable() -> SortableSpec {
        SortableSpec::new("posts")
            .sortable(["id", "title", "created_at", "updated_at"])
            .relation(relations::belongs_to::<Post, User>("author", "user_id").sortable(["name"]))
    }
}

/// `?title=..`, `?author_id=..` and `?created_after=2026-01-01` on the blog list (laravel-model-filter). `author_id`
/// calls the method `author`, `created_after` calls `createdAfter`, the PHP package's naming rules.
impl Filterable for Post {
    fn filter_query() -> Builder<Self> {
        Post::query()
    }

    fn model_filter() -> ModelFilter<Builder<Self>> {
        ModelFilter::<Builder<Self>>::new()
            .method("title", |query, value| {
                query.filter(Post::title.contains(value.as_str().unwrap_or_default()))
            })
            .method("author", |query, value| {
                let id = value
                    .as_i64()
                    .or_else(|| value.as_str().and_then(|id| id.parse().ok()))
                    .unwrap_or_default();

                query.filter(Post::user_id.eq(id))
            })
            .method("createdAfter", |query, value| {
                match value
                    .as_str()
                    .and_then(|date| format!("{date}T00:00:00Z").parse::<Timestamp>().ok())
                {
                    Some(since) => query.filter(Post::created_at.ge(since)),
                    None => query,
                }
            })
    }
}

/// The blog list is cached for a minute and flushed when a post changes (laravel-query-cache).
impl QueryCacheable for Post {
    fn cache_for() -> Option<CacheFor> {
        Some(CacheFor::minutes(1))
    }
}

/// Edits of the title and the body are kept as revisions (laravel-revisionable).
impl Revisionable for Post {
    fn revision_options() -> RevisionOptions {
        RevisionOptions::new()
            .keep(["title", "body", "user_id"])
            .formatted_field_name("user_id", "author")
            .null_string("nobody")
    }

    fn identifiable_name(&self) -> String {
        self.title.clone()
    }

    fn related() -> Vec<Related> {
        vec![Related::model::<User>("user_id", User::query)]
    }
}

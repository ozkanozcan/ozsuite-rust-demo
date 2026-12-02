use laravel::db::Builder;
use laravel::model::{Changes, Column, Draft, Hooks, model};
use laravel::time::Timestamp;
use laravel_slug::{HasSlug, SlugSettings, Source};
use laravel_sqids::EncodedModel;

#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub title: String,
    #[default]
    pub slug: String,
    pub body: String,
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

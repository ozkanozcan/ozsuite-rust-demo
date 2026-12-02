use laravel::prelude::*;
use laravel::view::View;
use laravel_404to301::{MissingUrl, Redirect as RedirectRule};

pub async fn index() -> laravel::Result<View> {
    let rules = RedirectRule::query().order_by(RedirectRule::id.asc()).get().await?;
    let missing = MissingUrl::query()
        .order_by(MissingUrl::hit_count.desc())
        .order_by(MissingUrl::id.asc())
        .limit(50)
        .get()
        .await?;

    Ok(view("admin.redirects", data! { rules, missing }))
}

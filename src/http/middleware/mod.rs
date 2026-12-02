use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Shares the current path with every view, for the navigation's active link. The breadcrumbs come from the
/// `breadcrumbs()` and `breadcrumbs_json_ld()` template functions of laravel-breadcrumbs.
#[middleware]
pub async fn share_page_context(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::view::share("current_path", request.path().to_owned());

    Ok(next.run(request).await)
}

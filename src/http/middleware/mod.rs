use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel_breadcrumbs::BreadcrumbsRequest;

/// Shares the current path and the trail of the matched route, as markup and as JSON-LD, with every view.
#[middleware]
pub async fn share_page_context(request: Request, next: Next) -> laravel::Result<Response> {
    let trail = request.breadcrumbs().await?;

    laravel::view::share("current_path", request.path().to_owned());
    laravel::view::share("breadcrumbs", trail.html().into_string());
    laravel::view::share("breadcrumbs_json_ld", trail.json_ld_script().into_string());

    Ok(next.run(request).await)
}

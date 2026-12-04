use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

/// A runnable example for the GraphQL page.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Example {
    pub title: &'static str,
    pub query: &'static str,
}

/// The example queries, run against `/graphql` from the page with `fetch`.
pub const EXAMPLES: &[Example] = &[
    Example {
        title: "Latest posts with their author (@paginate, @belongsTo)",
        query: "{\n  posts(first: 3) {\n    paginatorInfo { total currentPage lastPage }\n    data { id title created_at author { name } }\n  }\n}",
    },
    Example {
        title: "Filter and sort (@where, @orderBy)",
        query: "{\n  posts(title: \"%kargo%\", orderBy: [{ column: TITLE, order: ASC }], first: 5) {\n    data { title slug }\n  }\n}",
    },
    Example {
        title: "One post (@find)",
        query: "{\n  post(id: 1) {\n    title\n    body\n    author { name postsCount }\n  }\n}",
    },
    Example {
        title: "Users with counts and nested posts (@all, @count, @hasMany, @limit)",
        query: "{\n  users {\n    name\n    postsCount\n    posts(first: 2) { title }\n  }\n  postCount\n}",
    },
    Example {
        title: "Search by text (@like, @limit)",
        query: "{\n  searchPosts(title: \"Ödeme\", first: 3) { id title }\n}",
    },
];

pub async fn show() -> View {
    let endpoint = laravel::config()
        .section::<laravel_lighthouse::LighthouseConfig>()
        .route_uri
        .clone();

    view("graphql-demo", data! { examples => EXAMPLES, endpoint })
}

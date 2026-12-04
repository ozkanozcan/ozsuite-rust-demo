mod support;

use laravel::testing::prelude::*;
use laravel_lighthouse::MakesGraphQLRequests;

#[laravel::test(app = support::seeded_app)]
async fn posts_are_paginated_with_their_author(app: Application) {
    app.graphql("{ posts(first: 2) { paginatorInfo { total perPage } data { title author { name } } } }")
        .await
        .assert_ok()
        .assert_json_path("data.posts.paginatorInfo.total", 3 + app::seeders::GENERATED_POSTS)
        .assert_json_path("data.posts.paginatorInfo.perPage", 2);
}

#[laravel::test(app = support::seeded_app)]
async fn one_post_relations_and_counts_resolve(app: Application) {
    app.graphql("{ post(id: 1) { title author { name postsCount } } postCount }")
        .await
        .assert_ok()
        .assert_json_path("data.post.title", "Çalışma Şekli")
        .assert_json_path("data.post.author.name", "Ada Lovelace")
        .assert_json_path("data.postCount", 3 + app::seeders::GENERATED_POSTS);
}

#[laravel::test(app = support::seeded_app)]
async fn the_example_queries_of_the_page_run_without_errors(app: Application) {
    for example in app::http::handlers::graphql_demo::EXAMPLES {
        let response = app.graphql(example.query).await;

        response.assert_ok();
        assert!(
            !response.text().contains("\"errors\""),
            "{}: {}",
            example.title,
            response.text()
        );
    }
}

#[laravel::test]
async fn the_page_lists_the_examples(app: Application) {
    app.get("/graphql-demo")
        .await
        .assert_ok()
        .assert_see("@paginate")
        .assert_see_html(r#"data-endpoint="/graphql""#);
}

mod support;

use laravel::testing::prelude::*;

#[laravel::test(app = support::seeded_app)]
async fn migrations_and_seeders_are_generated_from_the_database(app: Application) {
    app.get("/developer")
        .await
        .assert_ok()
        .assert_see("_create_posts_table.rs")
        .assert_see("_create_users_table.rs")
        .assert_see(".create(\"posts\", |table| {")
        .assert_see("database/seeders/posts_table_seeder.rs")
        .assert_see("db::table(\"users\")")
        .assert_see("ada@example.com")
        .assert_dont_see("\"google2fa_secret\":");
}

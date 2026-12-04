use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.foreign_id("user_id").nullable().references("users").null_on_delete();
        })
        .await
}

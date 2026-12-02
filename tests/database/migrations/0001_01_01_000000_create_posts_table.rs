use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.increments("id");
            table.string("title");
            table.string("subtitle").nullable();
            table.string("slug").nullable();
            table.string("dummy").nullable();
            table.integer("author_id").nullable();
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("todos", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.string("title");
            table.boolean("done").default(false);
            table.timestamps();
        })
        .await?;

    Ok(())
}

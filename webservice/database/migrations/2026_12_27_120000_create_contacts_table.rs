use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contacts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").length(80);
            table.string("email").length(255);
            table.timestamps();

            table.index(["user_id", "name"]);
        })
        .await
}

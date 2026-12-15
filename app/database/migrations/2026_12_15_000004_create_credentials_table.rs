use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("credentials", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("provider");
            table.string("label");
            table.text("secret");
            table.string("last_four");
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}

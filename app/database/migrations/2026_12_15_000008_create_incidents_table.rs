use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("endpoint_id").constrained().cascade_on_delete();
            table.string("kind");
            table.string("title");
            table.text("detail");
            table.timestamp("opened_at");
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["user_id", "opened_at"]);
            table.index(["endpoint_id", "kind", "resolved_at"]);
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.text("webhook_url").nullable();
        })
        .await
}

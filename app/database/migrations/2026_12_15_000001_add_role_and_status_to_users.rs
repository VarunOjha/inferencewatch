use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("member");
            table.string("status").default("active");
            table.timestamp("last_seen_at").nullable();
        })
        .await
}

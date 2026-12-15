use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.decimal("monthly_budget", 12, 4).default("10");
            table.boolean("probes_paused").default(false);
        })
        .await
}

use laravel::db::Transaction;

/// Time to the first answer token, apart from TTFT, which now counts reasoning tokens too.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("samples", |table| {
            table.double("ttfa_ms").nullable();
        })
        .await
}

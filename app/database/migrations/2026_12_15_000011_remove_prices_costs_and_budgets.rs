use laravel::db::Transaction;

/// InferenceWatch measures how inference is served. It no longer tracks prices, cost or budgets.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    laravel::db::query!("UPDATE endpoints SET status = 'unknown' WHERE status = 'over_budget'").update().await?;
    laravel::db::query!("UPDATE benchmarks SET status = 'aborted' WHERE status = 'spend_cap'").update().await?;
    laravel::db::query!("DELETE FROM incidents WHERE kind = 'budget'").delete().await?;

    tx.schema()
        .alter("endpoints", |table| {
            table.drop_column(["input_price", "output_price", "daily_budget"]);
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.drop_column("monthly_budget");
        })
        .await?;
    tx.schema()
        .alter("samples", |table| {
            table.drop_column("cost");
        })
        .await?;
    tx.schema()
        .alter("benchmarks", |table| {
            table.drop_column(["max_cost", "forecast_cost", "cost"]);
        })
        .await
}

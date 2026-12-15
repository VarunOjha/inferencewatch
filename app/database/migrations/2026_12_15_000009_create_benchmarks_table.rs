use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("benchmarks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("endpoint_id").constrained().cascade_on_delete();
            table.string("status").default("queued");
            table.string("concurrency");
            table.integer("requests_per_stage");
            table.string("prompt").default("short");
            table.integer("max_tokens");
            table.double("max_cost");
            table.double("forecast_cost").default(0.0);
            table.double("cost").default(0.0);
            table.integer("requests_total");
            table.integer("requests_done").default(0);
            table.integer("errors").default(0);
            table.jsonb("stages");
            table.boolean("abort_requested").default(false);
            table.boolean("is_baseline").default(false);
            table.text("error").nullable();
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
            table.index(["endpoint_id", "is_baseline"]);
        })
        .await
}

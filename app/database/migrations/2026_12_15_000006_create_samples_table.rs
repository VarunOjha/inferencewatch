use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("samples", |table| {
            table.id();
            table.foreign_id("endpoint_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("benchmark_id").nullable();
            table.integer("stage").nullable();
            table.string("outcome");
            table.integer("http_status").nullable();
            table.double("ttft_ms").nullable();
            table.double("e2e_ms").nullable();
            table.double("tpot_ms").nullable();
            table.double("tokens_per_second").nullable();
            table.double("itl_p50_ms").nullable();
            table.double("itl_p95_ms").nullable();
            table.double("itl_max_ms").nullable();
            table.integer("prompt_tokens").nullable();
            table.integer("completion_tokens").nullable();
            table.boolean("tokens_reported").default(false);
            table.double("cost").default(0.0);
            table.string("upstream").nullable();
            table.text("error").nullable();
            table.timestamp("measured_at");

            table.index(["endpoint_id", "measured_at"]);
            table.index(["user_id", "measured_at"]);
            table.index(["benchmark_id"]);
        })
        .await
}

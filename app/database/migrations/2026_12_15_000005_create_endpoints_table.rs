use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("endpoints", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("credential_id").nullable().references("credentials").null_on_delete();
            table.string("name");
            table.string("provider");
            table.string("base_url");
            table.string("model");
            table.string("status").default("unknown");
            table.decimal("input_price", 18, 10).nullable();
            table.decimal("output_price", 18, 10).nullable();
            table.boolean("probe_enabled").default(true);
            table.integer("probe_interval_seconds").default(300);
            table.string("probe_prompt").default("short");
            table.integer("probe_max_tokens").default(32);
            table.integer("probe_timeout_seconds").default(30);
            table.decimal("daily_budget", 12, 4).default("0.25");
            table.integer("consecutive_failures").default(0);
            table.timestamp("last_probed_at").nullable();
            table.timestamp("next_probe_at").nullable();
            table.timestamps();

            table.index(["user_id"]);
            table.index(["probe_enabled", "next_probe_at"]);
        })
        .await
}

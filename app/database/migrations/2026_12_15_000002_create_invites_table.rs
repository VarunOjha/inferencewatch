use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invites", |table| {
            table.id();
            table.string("email");
            table.string("role").default("member");
            table.string("token_hash").unique();
            table.text("token");
            table.foreign_id("invited_by_id").references("users").cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();

            table.index(["email"]);
        })
        .await
}

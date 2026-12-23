use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id");
            table.string("token_id").unique();
            table.string("token_hash");
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await
}

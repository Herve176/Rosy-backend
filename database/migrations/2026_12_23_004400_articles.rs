use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.foreign_id("user_id");
            table.string("name");
            table.text("description");
            table.decimal("price", 10, 2);
            table.string("image_url").nullable();
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await
}

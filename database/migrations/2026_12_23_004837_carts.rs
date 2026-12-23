use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("carts", |table| {
        table.id();
        table.foreign_id("user_id");
        table.foreign_id("article_id");
        table.integer("quantity");
        table.decimal("total_price", 10, 2);
        table.timestamps();
    }).await?;
    Ok(())
}

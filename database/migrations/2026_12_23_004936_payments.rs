use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payments", |table| {
        table.id();
        table.foreign_id("order_id");
        table.string("payment_method");
        table.decimal("amount", 10, 2);
        table.string("currency");
        table.string("status");
        table.text("comments");
        table.timestamps();
    }).await?;
    Ok(())
}

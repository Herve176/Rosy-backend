use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
        table.id();
        table.foreign_id("user_id");
        table.foreign_id("cart_id");
        table.string("status");
        table.string("payment_method");
        table.float("total_amount");
        table.text("notes").nullable();
        table.timestamps();
    }).await?;
    Ok(())
}

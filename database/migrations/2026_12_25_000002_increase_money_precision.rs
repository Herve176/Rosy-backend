use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("carts", |table| {
            table.decimal("total_price", 20, 2).change();
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.decimal("total_amount", 20, 2).change();
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.decimal("amount", 20, 2).change();
        })
        .await
}

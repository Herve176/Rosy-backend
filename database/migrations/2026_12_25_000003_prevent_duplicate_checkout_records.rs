use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            table.unique("cart_id");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.unique("order_id");
        })
        .await
}

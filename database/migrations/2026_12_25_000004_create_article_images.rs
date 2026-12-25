use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("article_images", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.string("path").unique();
            table.string("thumbnail_path").unique();
            table.string("url");
            table.string("thumbnail_url");
            table.boolean("is_primary");
            table.integer("sort_order");
            table.integer("width");
            table.integer("height");
            table.big_integer("size_bytes");
            table.timestamps();
            table.index(["article_id", "sort_order"]);
        })
        .await
}

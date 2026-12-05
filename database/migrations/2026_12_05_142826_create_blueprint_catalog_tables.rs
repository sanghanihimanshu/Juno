use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blueprints", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
            table.text("description");
            table.integer("version").default(1);
            table.boolean("is_active").default(true);
        })
        .await?;

    tx.schema()
        .create("business_modules", |table| {
            table.id();
            table.string("slug").unique();
            table.string("name");
            table.text("description");
        })
        .await?;

    tx.schema()
        .create("blueprint_modules", |table| {
            table.id();
            table.foreign_id("blueprint_id").constrained().cascade_on_delete();
            table.foreign_id("business_module_id").constrained().restrict_on_delete();
            table.small_integer("sort_order").default(0);
            table.unique(["blueprint_id", "business_module_id"]);
        })
        .await
}

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.string("country_code").length(2);
            table.string("timezone").length(64);
            table.foreign_id("blueprint_id").nullable().references("blueprints").null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("organization_modules", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("business_module_id").constrained().restrict_on_delete();
            table.boolean("enabled").default(true);
            table.jsonb("settings").default("{}");
            table.timestamps();
            table.unique(["organization_id", "business_module_id"]);
        })
        .await
}

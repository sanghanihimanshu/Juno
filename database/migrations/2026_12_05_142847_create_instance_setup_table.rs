use laravel::db::AnyTransaction;
use laravel::db::col;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("instance_setup", |table| {
            table.id();
            table.string("bootstrap_key_hash").nullable();
            table.timestamp("bootstrap_key_created_at").nullable();
            table.foreign_id("first_admin_id").nullable().references("users").null_on_delete();
            table.timestamp("bootstrap_claimed_at").nullable();
            table
                .foreign_id("organization_id")
                .nullable()
                .unique()
                .references("organizations")
                .null_on_delete();
            table.timestamp("blueprint_applied_at").nullable();
            table.timestamp("setup_completed_at").nullable();
            table.check("instance_setup_singleton_check", col("id").eq(1));
        })
        .await?;

    tx.query(
        "INSERT INTO instance_setup (id, first_admin_id, bootstrap_claimed_at)
         VALUES (
            1,
            (SELECT id FROM users ORDER BY id LIMIT 1),
            CASE WHEN EXISTS (SELECT 1 FROM users) THEN CURRENT_TIMESTAMP ELSE NULL END
         )",
    )
    .statement()
    .await?;

    Ok(())
}

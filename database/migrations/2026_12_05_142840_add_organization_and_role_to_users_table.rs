use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.foreign_id("organization_id").nullable().constrained().null_on_delete();
            table.enumeration("role", ["owner", "member"]).default("member");
        })
        .await?;

    tx.query(
        "UPDATE users SET role = 'owner' WHERE id = (SELECT id FROM users ORDER BY id LIMIT 1)",
    )
    .statement()
    .await?;

    Ok(())
}

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO blueprints (slug, name, description)
         VALUES
            ('services', 'Services', 'Clients, projects, time, and invoicing'),
            ('retail-stock', 'Retail & stock', 'Products, purchasing, inventory, and sales'),
            ('blank', 'Start from blank', 'Build your own modules and workflows')
         ON CONFLICT (slug) DO NOTHING",
    )
    .statement()
    .await?;

    tx.query(
        "INSERT INTO business_modules (slug, name, description)
         VALUES
            ('contacts', 'Contacts', 'People and organizations you work with'),
            ('projects', 'Projects', 'Work delivered for customers'),
            ('tasks', 'Tasks', 'Individual pieces of work'),
            ('time', 'Time', 'Time entries and billable hours'),
            ('invoices', 'Invoices', 'Customer billing and payment tracking'),
            ('products', 'Products', 'Items and services offered for sale'),
            ('inventory', 'Inventory', 'Stock levels and locations'),
            ('purchasing', 'Purchasing', 'Supplier orders and receipts'),
            ('sales', 'Sales', 'Orders and customer transactions')
         ON CONFLICT (slug) DO NOTHING",
    )
    .statement()
    .await?;

    tx.query(
        "INSERT INTO blueprint_modules (blueprint_id, business_module_id, sort_order)
         SELECT blueprints.id, business_modules.id, proposed.sort_order
         FROM (VALUES
            ('services', 'contacts', 1),
            ('services', 'projects', 2),
            ('services', 'tasks', 3),
            ('services', 'time', 4),
            ('services', 'invoices', 5),
            ('retail-stock', 'products', 1),
            ('retail-stock', 'inventory', 2),
            ('retail-stock', 'purchasing', 3),
            ('retail-stock', 'sales', 4)
         ) AS proposed(blueprint_slug, module_slug, sort_order)
         JOIN blueprints ON blueprints.slug = proposed.blueprint_slug
         JOIN business_modules ON business_modules.slug = proposed.module_slug
         ON CONFLICT (blueprint_id, business_module_id) DO NOTHING",
    )
    .statement()
    .await?;

    Ok(())
}

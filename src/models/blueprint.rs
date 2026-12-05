use laravel::model::model;

#[model]
pub struct Blueprint {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub description: String,
    #[default]
    pub version: i32,
    #[default]
    pub is_active: bool,
}

#[model]
pub struct BusinessModule {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub description: String,
}

#[model]
pub struct BlueprintModule {
    pub id: u64,
    pub blueprint_id: u64,
    pub business_module_id: u64,
    #[default]
    pub sort_order: i16,
}

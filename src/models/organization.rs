use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct Organization {
    pub id: u64,
    pub name: String,
    pub country_code: String,
    pub timezone: String,
    pub blueprint_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct OrganizationModule {
    pub id: u64,
    pub organization_id: u64,
    pub business_module_id: u64,
    #[default]
    pub enabled: bool,
    #[default]
    pub settings: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "instance_setup")]
pub struct InstanceSetup {
    pub id: u64,
    #[serde(skip)]
    pub bootstrap_key_hash: Option<PasswordHash>,
    pub bootstrap_key_created_at: Option<Timestamp>,
    pub first_admin_id: Option<u64>,
    pub bootstrap_claimed_at: Option<Timestamp>,
    pub organization_id: Option<u64>,
    pub blueprint_applied_at: Option<Timestamp>,
    pub setup_completed_at: Option<Timestamp>,
}

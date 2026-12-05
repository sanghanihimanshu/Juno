use laravel::console::{Console, command};
use laravel::hash;
use laravel::model::update;

use crate::models::InstanceSetup;

/// Generate a single-use key for the first administrator setup flow.
#[command("juno:setup-key")]
pub async fn setup_key(console: &mut Console) -> laravel::Result<u8> {
    let mut setup = InstanceSetup::find_or_fail(1).await?;

    if setup.first_admin_id.is_some() {
        console.error("The first administrator has already been created.");
        return Ok(1);
    }

    let key = laravel::str::random(48);
    let key_hash = hash::make(&key).await?;

    console.line("Generating a new key invalidates any previously generated setup key.");
    update!(setup {
        bootstrap_key_hash: Some(key_hash),
        bootstrap_key_created_at: laravel::now(),
    })
    .await?;

    console.line(format!("One-time Juno setup key: {key}"));
    Ok(0)
}

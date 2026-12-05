use laravel::db;
use laravel::hash;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Blueprint, BlueprintModule, BusinessModule, InstanceSetup, Organization, User, UserRole};

pub async fn create_first_admin(
    name: &str,
    email: &str,
    password: &laravel::hash::Password,
    key: &str,
) -> laravel::Result<User> {
    db::transaction(async |_| {
        let mut setup: InstanceSetup = db::table("instance_setup")
            .lock_for_update()
            .find(1)
            .await?
            .or_abort(404)?;

        if setup.first_admin_id.is_some() {
            invalid!(setup_key => "The first administrator has already been created.");
        }

        let Some(key_hash) = setup.bootstrap_key_hash.as_ref() else {
            invalid!(setup_key => "A setup key has not been generated. Ask the server operator to generate one.");
        };

        if !hash::check(key, key_hash).await {
            invalid!(setup_key => "This key does not match the current setup key. Ask the operator for the latest key.");
        }

        let user = create!(User {
            name,
            email,
            password,
            role: UserRole::Owner,
        })
        .await?;

        update!(setup {
            bootstrap_key_hash: None::<laravel::hash::PasswordHash>,
            first_admin_id: user.id,
            bootstrap_claimed_at: laravel::now(),
        })
        .await?;

        Ok(user)
    })
    .await
}

pub async fn create_organization(
    user: &mut User,
    name: &str,
    country_code: &str,
    timezone: &str,
) -> laravel::Result<Organization> {
    db::transaction(async |_| {
        let mut setup: InstanceSetup = db::table("instance_setup")
            .lock_for_update()
            .find(1)
            .await?
            .or_abort(404)?;

        if setup.first_admin_id != Some(user.id) || setup.organization_id.is_some() {
            invalid!(name => "The organization setup is not available for this account.");
        }

        let organization = create!(Organization {
            name,
            country_code,
            timezone,
        })
        .await?;

        update!(user {
            organization_id: organization.id
        })
        .await?;
        update!(setup {
            organization_id: Some(organization.id)
        })
        .await?;

        Ok(organization)
    })
    .await
}

pub async fn select_blueprint(user: &User, blueprint_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let setup: InstanceSetup = db::table("instance_setup")
            .lock_for_update()
            .find(1)
            .await?
            .or_abort(404)?;

        let Some(organization_id) = setup.organization_id else {
            invalid!(blueprint_id => "Complete organization details before choosing a blueprint.");
        };

        if setup.first_admin_id != Some(user.id) {
            invalid!(blueprint_id => "Only the first administrator can choose the initial blueprint.");
        }

        if setup.blueprint_applied_at.is_some() {
            invalid!(blueprint_id => "A blueprint has already been applied.");
        }

        let Some(blueprint) = Blueprint::query()
            .filter(Blueprint::id.eq(blueprint_id) & Blueprint::is_active.eq(true))
            .first()
            .await?
        else {
            invalid!(blueprint_id => "Choose an available blueprint.");
        };

        let mut organization = Organization::find_or_fail(organization_id).await?;
        update!(organization {
            blueprint_id: Some(blueprint.id)
        })
        .await?;

        Ok(())
    })
    .await
}

pub async fn complete(user: &User) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let mut setup: InstanceSetup = db::table("instance_setup")
            .lock_for_update()
            .find(1)
            .await?
            .or_abort(404)?;

        if setup.first_admin_id != Some(user.id) || setup.setup_completed_at.is_some() {
            invalid!(setup => "The initial setup is not available for this account.");
        }

        let Some(organization_id) = setup.organization_id else {
            invalid!(setup => "Create an organization before completing setup.");
        };
        let organization = Organization::find_or_fail(organization_id).await?;
        let Some(blueprint_id) = organization.blueprint_id else {
            invalid!(setup => "Choose a blueprint before completing setup.");
        };

        let is_active = Blueprint::query()
            .filter(Blueprint::id.eq(blueprint_id) & Blueprint::is_active.eq(true))
            .exists()
            .await?;

        if !is_active {
            invalid!(setup => "The selected blueprint is no longer available. Choose another blueprint.");
        }

        db::query!(
            tx,
            "INSERT INTO organization_modules
                (organization_id, business_module_id, enabled, settings, created_at, updated_at)
             SELECT {organization_id}, business_module_id, TRUE, jsonb_build_object(), CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
             FROM blueprint_modules
             WHERE blueprint_id = {blueprint_id}
             ON CONFLICT (organization_id, business_module_id) DO NOTHING"
        )
        .insert()
        .await?;

        let now = laravel::now();
        update!(setup {
            blueprint_applied_at: now.clone(),
            setup_completed_at: now,
        })
        .await?;

        Ok(())
    })
    .await
}

pub async fn modules_for_blueprint(blueprint_id: u64) -> laravel::Result<Vec<String>> {
    let blueprint_modules = BlueprintModule::query()
        .filter(BlueprintModule::blueprint_id.eq(blueprint_id))
        .get()
        .await?;
    let catalog = BusinessModule::query().get().await?;

    Ok(blueprint_modules
        .iter()
        .filter_map(|included| {
            catalog
                .iter()
                .find(|module| module.id == included.business_module_id)
                .map(|module| module.name.clone())
        })
        .collect())
}

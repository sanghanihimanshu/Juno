use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions;
use crate::models::{Blueprint, BlueprintModule, BusinessModule, InstanceSetup, Organization, User, UserRole};

#[derive(Serialize)]
struct BlueprintOption {
    id: u64,
    slug: String,
    name: String,
    description: String,
    modules: Vec<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateFirstAdmin {
    #[validate(required)]
    setup_key: String,
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed, min_length(12))]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateOrganization {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(uppercase)]
    #[validate(required, regex(r"\A[A-Z]{2}\z"))]
    country_code: String,
    #[validate(required, timezone, max_length(64))]
    timezone: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ApplyBlueprint {
    #[validate(required, exists(Blueprint::id))]
    blueprint_id: u64,
}

pub async fn show_first_admin() -> laravel::Result<Page> {
    let setup = InstanceSetup::find_or_fail(1).await?;

    Ok(inertia::render(
        "Setup/Admin",
        props! {
            "available" => setup.first_admin_id.is_none(),
            "key_generated" => setup.bootstrap_key_hash.is_some(),
        },
    ))
}

pub async fn create_first_admin(auth: Auth<User>, Valid(form): Valid<CreateFirstAdmin>) -> laravel::Result<Redirect> {
    let user = actions::setup::create_first_admin(&form.name, &form.email, &form.password, &form.setup_key).await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/setup/organization"))
}

pub async fn show_organization(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_setup_access(&user).await?;

    let organization = match user.organization_id {
        Some(id) => Some(Organization::find_or_fail(id).await?),
        None => None,
    };

    Ok(inertia::render("Setup/Organization", props! { organization }))
}

pub async fn store_organization(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<CreateOrganization>,
) -> laravel::Result<Redirect> {
    ensure_setup_access(&user).await?;
    actions::setup::create_organization(&mut user, &form.name, &form.country_code, &form.timezone).await?;

    Ok(Redirect::to("/setup/blueprint"))
}

pub async fn show_blueprints(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_setup_access(&user).await?;

    let records = Blueprint::query()
        .filter(Blueprint::is_active.eq(true))
        .order_by(Blueprint::name)
        .get()
        .await?;
    let blueprint_modules = BlueprintModule::query().get().await?;
    let modules = BusinessModule::query().get().await?;
    let blueprints = records
        .into_iter()
        .map(|blueprint| BlueprintOption {
            id: blueprint.id,
            slug: blueprint.slug.clone(),
            name: blueprint.name.clone(),
            description: blueprint.description.clone(),
            modules: blueprint_modules
                .iter()
                .filter(|item| item.blueprint_id == blueprint.id)
                .filter_map(|item| {
                    modules
                        .iter()
                        .find(|module| module.id == item.business_module_id)
                        .map(|module| module.name.clone())
                })
                .collect(),
        })
        .collect::<Vec<_>>();

    Ok(inertia::render("Setup/Blueprint", props! { blueprints }))
}

pub async fn store_blueprint(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ApplyBlueprint>,
) -> laravel::Result<Redirect> {
    ensure_setup_access(&user).await?;
    actions::setup::select_blueprint(&user, form.blueprint_id).await?;

    Ok(Redirect::to("/setup/review"))
}

pub async fn show_review(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_setup_access(&user).await?;
    let setup = InstanceSetup::find_or_fail(1).await?;
    let Some(organization_id) = setup.organization_id else {
        return Ok(inertia::render(
            "Setup/Review",
            props! {
                "ready" => false,
                "organization" => Option::<Organization>::None,
                "blueprint" => Option::<Blueprint>::None,
                "modules" => Vec::<String>::new(),
            },
        ));
    };

    let organization = Organization::find_or_fail(organization_id).await?;
    let blueprint = match organization.blueprint_id {
        Some(id) => Some(Blueprint::find_or_fail(id).await?),
        None => None,
    };
    let modules = match organization.blueprint_id {
        Some(id) => actions::setup::modules_for_blueprint(id).await?,
        None => Vec::new(),
    };

    Ok(inertia::render(
        "Setup/Review",
        props! {
            "ready" => blueprint.is_some(),
            organization,
            blueprint,
            modules,
        },
    ))
}

pub async fn complete(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ensure_setup_access(&user).await?;
    actions::setup::complete(&user).await?;

    Ok(Redirect::to("/app"))
}

async fn ensure_setup_access(user: &User) -> laravel::Result<()> {
    let setup = InstanceSetup::find_or_fail(1).await?;
    if user.role != UserRole::Owner || setup.first_admin_id != Some(user.id) || setup.setup_completed_at.is_some() {
        return Err(laravel::abort(403));
    }

    Ok(())
}

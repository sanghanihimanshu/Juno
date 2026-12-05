use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{InstanceSetup, Organization, User};

pub async fn landing(auth: Auth<User>) -> laravel::Result<Redirect> {
    if auth.check().await? {
        return Ok(Redirect::to("/app"));
    }

    Ok(Redirect::to("/login"))
}

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let setup = InstanceSetup::find_or_fail(1).await?;
    let setup_url = if setup.first_admin_id == Some(user.id) && setup.setup_completed_at.is_none() {
        match setup.organization_id {
            None => Some("/setup/organization"),
            Some(_) if setup.blueprint_applied_at.is_some() => Some("/setup/review"),
            Some(id) => {
                let organization = Organization::find_or_fail(id).await?;
                Some(if organization.blueprint_id.is_some() {
                    "/setup/review"
                } else {
                    "/setup/blueprint"
                })
            }
        }
    } else {
        None
    };

    Ok(inertia::render(
        "App",
        props! {
            "name" => &user.name,
            "email" => &user.email,
            "setup_pending" => setup.setup_completed_at.is_none(),
            "setup_url" => setup_url,
        },
    ))
}

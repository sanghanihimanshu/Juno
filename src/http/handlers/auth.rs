use laravel::auth::{Auth, Passwords};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{InstanceSetup, Organization, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed, min_length(12))]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> laravel::Result<Page> {
    let setup = InstanceSetup::find_or_fail(1).await?;

    if setup.first_admin_id.is_none() {
        return Ok(inertia::render(
            "Setup/Admin",
            props! {
                "available" => true,
                "key_generated" => setup.bootstrap_key_hash.is_some(),
            },
        ));
    }

    let organization_name = match setup.organization_id {
        Some(id) => Some(Organization::find_or_fail(id).await?.name),
        None => None,
    };

    Ok(inertia::render("auth/Login", props! { organization_name }))
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    let user = auth.user().await?.or_abort(401)?;
    let setup = InstanceSetup::find_or_fail(1).await?;
    let next = if setup.first_admin_id == Some(user.id) && setup.setup_completed_at.is_none() {
        if setup.organization_id.is_none() {
            "/setup/organization"
        } else if setup.blueprint_applied_at.is_none() {
            "/setup/blueprint"
        } else {
            "/setup/review"
        }
    } else {
        "/app"
    };

    Ok(Redirect::to(next))
}

pub async fn logout(auth: Auth<User>, inertia: inertia::Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        "If an account matches and email delivery is enabled, a reset link will be sent. Otherwise, contact your Juno administrator.",
    ))
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let email = email.to_lowercase();

    if passwords.validate(&email, &token).await?.is_none() {
        return Ok(inertia::render("auth/ResetLinkExpired", props! {}));
    }

    Ok(inertia::render(
        "auth/ResetPassword",
        props! { "token" => token, "email" => email },
    ))
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Redirect::to("/login").with("status", "Your password has been reset."))
}

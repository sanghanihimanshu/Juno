use app::models::{Blueprint, InstanceSetup, OrganizationModule, User};
use laravel::hash;
use laravel::model::update;
use laravel::testing::prelude::*;

async fn set_setup_key(key: &str) -> laravel::Result<()> {
    let mut setup = InstanceSetup::find_or_fail(1).await?;
    let key_hash = hash::make(key).await?;

    update!(setup {
        bootstrap_key_hash: Some(key_hash),
        bootstrap_key_created_at: laravel::now(),
    })
    .await?;

    Ok(())
}

async fn create_admin(app: &Application, key: &str) -> laravel::Result<User> {
    app.post("/setup/admin")
        .form([
            ("setup_key", key),
            ("name", "Juno Owner"),
            ("email", "owner@example.test"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/setup/organization");

    User::query()
        .filter(User::email.eq("owner@example.test"))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(500))
}

#[laravel::test]
async fn first_admin_requires_a_valid_single_use_setup_key(app: Application) -> laravel::Result<()> {
    app.command("juno:setup-key")
        .await
        .assert_successful()
        .assert_output_contains("One-time Juno setup key:");

    let setup = InstanceSetup::find_or_fail(1).await?;
    assert!(setup.bootstrap_key_hash.is_some());

    set_setup_key("first-run-key").await?;

    app.get("/login").await.assert_inertia().component("Setup/Admin");

    app.post("/setup/admin")
        .form([
            ("setup_key", "wrong-key"),
            ("name", "Juno Owner"),
            ("email", "owner@example.test"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["setup_key"]);

    app.assert_database_empty("users").await;

    let user = create_admin(&app, "first-run-key").await?;
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": "owner@example.test", "role": "owner" }),
    )
    .await;

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/login");

    app.post("/setup/admin")
        .form([
            ("setup_key", "first-run-key"),
            ("name", "Second Owner"),
            ("email", "second@example.test"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["setup_key"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn first_admin_can_finish_organization_and_blueprint_setup(app: Application) -> laravel::Result<()> {
    set_setup_key("first-run-key").await?;
    let user = create_admin(&app, "first-run-key").await?;

    app.post("/setup/organization")
        .acting_as(&user)
        .form([
            ("name", "Juno Studio"),
            ("country_code", "J1"),
            ("timezone", "Asia/Tokyo"),
        ])
        .await
        .assert_invalid(&["country_code"]);

    app.post("/setup/organization")
        .acting_as(&user)
        .form([
            ("name", "Juno Studio"),
            ("country_code", "jp"),
            ("timezone", "Asia/Tokyo"),
        ])
        .await
        .assert_redirect_to("/setup/blueprint");

    app.assert_database_has(
        "organizations",
        json!({ "name": "Juno Studio", "country_code": "JP", "timezone": "Asia/Tokyo" }),
    )
    .await;

    app.post("/setup/organization")
        .acting_as(&user)
        .form([
            ("name", "Another Organization"),
            ("country_code", "jp"),
            ("timezone", "Asia/Tokyo"),
        ])
        .await
        .assert_invalid(&["name"]);

    let blueprint = Blueprint::query()
        .filter(Blueprint::slug.eq("services"))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(500))?;

    app.post("/setup/blueprint")
        .acting_as(&user)
        .form([("blueprint_id", "999999")])
        .await
        .assert_invalid(&["blueprint_id"]);

    app.post("/setup/blueprint")
        .acting_as(&user)
        .form([("blueprint_id", blueprint.id.to_string())])
        .await
        .assert_redirect_to("/setup/review");

    assert_eq!(OrganizationModule::query().count().await?, 0);

    app.post("/setup/complete")
        .acting_as(&user)
        .await
        .assert_redirect_to("/app");

    assert_eq!(OrganizationModule::query().count().await?, 5);
    let setup = InstanceSetup::find_or_fail(1).await?;
    assert!(setup.setup_completed_at.is_some());

    Ok(())
}

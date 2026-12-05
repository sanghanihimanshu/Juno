use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn members_can_reset_passwords_without_disclosing_unknown_emails(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.to_uppercase())])
        .await
        .assert_redirect();

    app.post("/forgot-password")
        .form([("email", "unknown@example.test")])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    let token = emails[0].mailable().token.clone();

    let reset_url = format!("/reset-password/{token}?email={}", user.email);
    app.get(&reset_url)
        .await
        .assert_inertia()
        .component("auth/ResetPassword");

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "correct-horse-battery-2"),
            ("password_confirmation", "correct-horse-battery-2"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "another-correct-password"),
            ("password_confirmation", "another-correct-password"),
        ])
        .await
        .assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "correct-horse-battery-2")])
        .await
        .assert_redirect_to("/app");

    Ok(())
}

#[laravel::test]
async fn expired_password_links_offer_a_recovery_path(app: Application) -> laravel::Result<()> {
    app.get("/reset-password/not-a-valid-token?email=member@example.test")
        .await
        .assert_inertia()
        .component("auth/ResetLinkExpired");

    Ok(())
}

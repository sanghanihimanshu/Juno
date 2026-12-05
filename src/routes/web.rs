use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, setup, welcome};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(8).bucket("login"));
        route.get("/setup/admin", setup::show_first_admin);
        route
            .post("/setup/admin", setup::create_first_admin)
            .middleware(Throttle::per_minute(5).bucket("first-admin-setup"));
        route.get("/forgot-password", auth::show_forgot_password);
        route
            .post("/forgot-password", auth::send_reset_link)
            .middleware(Throttle::per_minute(5).bucket("password-reset-request"));
        route.get("/reset-password/{token}", auth::show_reset_password);
        route
            .post("/reset-password", auth::reset_password)
            .middleware(Throttle::per_minute(5).bucket("password-reset"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/app", welcome::show);
        route.get("/setup/organization", setup::show_organization);
        route.post("/setup/organization", setup::store_organization);
        route.get("/setup/blueprint", setup::show_blueprints);
        route.post("/setup/blueprint", setup::store_blueprint);
        route.get("/setup/review", setup::show_review);
        route.post("/setup/complete", setup::complete);
        route.post("/logout", auth::logout);
    });

    route.get("/", welcome::landing);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

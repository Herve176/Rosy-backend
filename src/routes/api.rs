use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::auth::ApiTokenGuard;
use crate::http::handlers::{carts, orders, payments, users};
use crate::http::middleware::require_admin;
use crate::routes::controller;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/users", users::store).middleware(Throttle::per_minute(5));
    route.post("/login", users::login).middleware(Throttle::per_minute(5));
    route
        .post("/logout", users::logout)
        .middleware(Throttle::per_minute(10).bucket("logout"));
    controller::routes(route);

    route.middleware(Authenticate::via::<ApiTokenGuard>()).group(|route| {
        route.middleware(require_admin).group(controller::writes);
        route.get("/users/me", users::show);
        route.patch("/users/me", users::update);
        route.get("/carts", carts::index);
        route.post("/carts", carts::store);
        route.get("/carts/{id}", carts::show);
        route.put("/carts/{id}", carts::replace);
        route.patch("/carts/{id}", carts::update);
        route.delete("/carts/{id}", carts::destroy);
        route.get("/orders", orders::index);
        route.post("/orders", orders::store);
        route.get("/orders/{id}", orders::show);
        route.get("/payments", payments::index);
        route.post("/payments", payments::store);
        route.get("/payments/{id}", payments::show);
    });

    route.fallback(async || laravel::abort(404));
}

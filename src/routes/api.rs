use laravel::prelude::*;
use serde_json::json;

use crate::routes::controller;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    controller::routes(route);

    route.fallback(async || laravel::abort(404));
}

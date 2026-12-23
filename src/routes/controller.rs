// src/routes/api.rs
use laravel::prelude::*;

use crate::http::handlers::articles;

pub fn routes(route: &mut Router) {
    route.get("/articles", articles::index);
    route.get("/articles/{id}", articles::show);
    route.post("/articles", articles::store);
}

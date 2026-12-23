// src/routes/api.rs
use laravel::prelude::*;

use crate::http::handlers::articles;

pub fn routes(route: &mut Router) {
    route.get("/articles", articles::index);
    route.get("/articles/{id}", articles::show);
    route.post("/articles", articles::store);
    route.put("/articles/{id}", articles::replace);
    route.patch("/articles/{id}", articles::update);
    route.delete("/articles/{id}", articles::destroy);
}

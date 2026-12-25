use laravel::prelude::*;

use crate::http::handlers::articles;

pub fn routes(route: &mut Router) {
    route.get("/articles", articles::index);
    route.get("/articles/{id}", articles::show);
    route.get("/articles/{id}/images", articles::images);
    route.get("/images/products/{filename}", articles::show_image);
}

pub fn writes(route: &mut Router) {
    route.post("/articles", articles::store);
    route.put("/articles/{id}", articles::replace);
    route.patch("/articles/{id}", articles::update);
    route.delete("/articles/{id}", articles::destroy);
    route.post("/articles/{id}/image", articles::upload_image);
    route.delete("/articles/{id}/image", articles::delete_image);
    route.post("/articles/{id}/images", articles::upload_gallery_image);
    route.put("/articles/{id}/images/{image_id}", articles::replace_gallery_image);
    route.delete("/articles/{id}/images/{image_id}", articles::delete_gallery_image);
    route.patch("/articles/{id}/images/{image_id}/primary", articles::set_primary_image);
    route.patch("/articles/{id}/images/reorder", articles::reorder_images);
}

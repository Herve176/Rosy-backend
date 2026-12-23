use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{Cart, User};
use crate::repositories::article_repository::MySqlArticleRepository;
use crate::repositories::cart_repository::MySqlCartRepository;
use crate::services::cart_service::CartService;

#[laravel::input]
#[validate(anyone)]
pub struct StoreCart {
    #[validate(required, exists(crate::models::Article::id))]
    pub article_id: u64,
    #[validate(required, min_value(1))]
    pub quantity: i32,
}

#[laravel::input]
#[validate(anyone)]
pub struct PatchCart {
    #[validate(required, exists(crate::models::Article::id))]
    pub article_id: Sometimes<u64>,
    #[validate(required, min_value(1))]
    pub quantity: Sometimes<i32>,
}

fn service() -> CartService<MySqlCartRepository, MySqlArticleRepository> {
    CartService::new(MySqlCartRepository, MySqlArticleRepository)
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Cart>>> {
    Ok(Json(service().list(user.id).await?))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<Cart>> {
    Ok(Json(service().get(user.id, id).await?))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StoreCart>) -> laravel::Result<Json<Cart>> {
    Ok(Json(service().create(user.id, input.article_id, input.quantity).await?))
}

pub async fn replace(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<StoreCart>,
) -> laravel::Result<Json<Cart>> {
    Ok(Json(
        service()
            .update(user.id, id, Some(input.article_id), Some(input.quantity))
            .await?,
    ))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<PatchCart>,
) -> laravel::Result<Json<Cart>> {
    let article_id = input.article_id.present().copied();
    let quantity = input.quantity.present().copied();
    Ok(Json(service().update(user.id, id, article_id, quantity).await?))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<NoContent> {
    service().delete(user.id, id).await?;
    Ok(NoContent)
}

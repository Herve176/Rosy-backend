use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{Order, User};
use crate::repositories::article_repository::MySqlArticleRepository;
use crate::repositories::cart_repository::MySqlCartRepository;
use crate::repositories::order_repository::MySqlOrderRepository;
use crate::services::order_service::OrderService;

#[laravel::input]
#[validate(anyone)]
pub struct StoreOrder {
    #[validate(required, exists(crate::models::Cart::id))]
    pub cart_id: u64,
    #[validate(required, max_length(255))]
    pub payment_method: String,
    pub notes: Option<String>,
}

fn service() -> OrderService<MySqlOrderRepository, MySqlCartRepository, MySqlArticleRepository> {
    OrderService::new(MySqlOrderRepository, MySqlCartRepository, MySqlArticleRepository)
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Order>>> {
    Ok(Json(service().list(user.id).await?))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<Order>> {
    Ok(Json(service().get(user.id, id).await?))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StoreOrder>) -> laravel::Result<Json<Order>> {
    Ok(Json(
        service()
            .create(user.id, input.cart_id, input.payment_method, input.notes)
            .await?,
    ))
}

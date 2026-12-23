use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::models::{Payment, User};
use crate::repositories::order_repository::MySqlOrderRepository;
use crate::repositories::payment_repository::MySqlPaymentRepository;
use crate::services::payment_service::PaymentService;

#[laravel::input]
#[validate(anyone)]
pub struct StorePayment {
    #[validate(required, exists(crate::models::Order::id))]
    pub order_id: u64,
    pub comments: Option<String>,
}

fn service() -> PaymentService<MySqlPaymentRepository, MySqlOrderRepository> {
    PaymentService::new(MySqlPaymentRepository, MySqlOrderRepository)
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Payment>>> {
    Ok(Json(service().list(user.id).await?))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<Payment>> {
    Ok(Json(service().get(user.id, id).await?))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StorePayment>) -> laravel::Result<Json<Payment>> {
    Ok(Json(service().create(user.id, input.order_id, input.comments).await?))
}

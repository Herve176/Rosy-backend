use std::future::Future;

use laravel::OrAbort;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::Order;

pub trait OrderRepository {
    fn list_for_user(&self, user_id: u64) -> impl Future<Output = laravel::Result<Vec<Order>>> + Send;
    fn find_for_user(&self, user_id: u64, id: u64) -> impl Future<Output = laravel::Result<Order>> + Send;
    fn find_for_cart(&self, cart_id: u64) -> impl Future<Output = laravel::Result<Option<Order>>> + Send;
    fn create(
        &self,
        user_id: u64,
        cart_id: u64,
        payment_method: String,
        total_amount: Decimal,
        notes: Option<String>,
    ) -> impl Future<Output = laravel::Result<Order>> + Send;
}

pub struct MySqlOrderRepository;

impl OrderRepository for MySqlOrderRepository {
    async fn list_for_user(&self, user_id: u64) -> laravel::Result<Vec<Order>> {
        Order::query()
            .filter(Order::user_id.eq(user_id))
            .order_by(Order::id.desc())
            .get()
            .await
    }

    async fn find_for_user(&self, user_id: u64, id: u64) -> laravel::Result<Order> {
        Order::query()
            .filter(Order::user_id.eq(user_id) & Order::id.eq(id))
            .first()
            .await?
            .or_abort(404)
    }

    async fn find_for_cart(&self, cart_id: u64) -> laravel::Result<Option<Order>> {
        Order::query().filter(Order::cart_id.eq(cart_id)).first().await
    }

    async fn create(
        &self,
        user_id: u64,
        cart_id: u64,
        payment_method: String,
        total_amount: Decimal,
        notes: Option<String>,
    ) -> laravel::Result<Order> {
        create!(Order {
            user_id,
            cart_id,
            payment_method,
            total_amount,
            status: "pending",
            notes,
        })
        .await
    }
}

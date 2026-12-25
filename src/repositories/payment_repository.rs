use std::future::Future;

use laravel::OrAbort;
use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::{Order, Payment};

pub trait PaymentRepository {
    fn list_for_user(&self, user_id: u64) -> impl Future<Output = laravel::Result<Vec<Payment>>> + Send;
    fn find_for_user(&self, user_id: u64, id: u64) -> impl Future<Output = laravel::Result<Payment>> + Send;
    fn find_for_order(&self, order_id: u64) -> impl Future<Output = laravel::Result<Option<Payment>>> + Send;
    fn create(
        &self,
        order_id: u64,
        payment_method: String,
        amount: Decimal,
        comments: String,
    ) -> impl Future<Output = laravel::Result<Payment>> + Send;
}

pub struct MySqlPaymentRepository;

impl PaymentRepository for MySqlPaymentRepository {
    async fn list_for_user(&self, user_id: u64) -> laravel::Result<Vec<Payment>> {
        Payment::query()
            .has_where(Payment::order, Order::user_id.eq(user_id))
            .order_by(Payment::id.desc())
            .get()
            .await
    }

    async fn find_for_user(&self, user_id: u64, id: u64) -> laravel::Result<Payment> {
        Payment::query()
            .filter(Payment::id.eq(id))
            .has_where(Payment::order, Order::user_id.eq(user_id))
            .first()
            .await?
            .or_abort(404)
    }

    async fn find_for_order(&self, order_id: u64) -> laravel::Result<Option<Payment>> {
        Payment::query().filter(Payment::order_id.eq(order_id)).first().await
    }

    async fn create(
        &self,
        order_id: u64,
        payment_method: String,
        amount: Decimal,
        comments: String,
    ) -> laravel::Result<Payment> {
        create!(Payment {
            order_id,
            payment_method,
            amount,
            currency: "EUR",
            status: "pending",
            comments,
        })
        .await
    }
}

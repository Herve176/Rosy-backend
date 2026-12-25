use crate::models::Payment;
use crate::repositories::order_repository::OrderRepository;
use crate::repositories::payment_repository::PaymentRepository;

pub struct PaymentService<P, O> {
    payments: P,
    orders: O,
}

impl<P: PaymentRepository, O: OrderRepository> PaymentService<P, O> {
    pub fn new(payments: P, orders: O) -> Self {
        Self { payments, orders }
    }

    pub async fn list(&self, user_id: u64) -> laravel::Result<Vec<Payment>> {
        self.payments.list_for_user(user_id).await
    }

    pub async fn get(&self, user_id: u64, id: u64) -> laravel::Result<Payment> {
        self.payments.find_for_user(user_id, id).await
    }

    pub async fn create(&self, user_id: u64, order_id: u64, comments: Option<String>) -> laravel::Result<Payment> {
        laravel::db::transaction(async |_| {
            let order = self.orders.find_for_user(user_id, order_id).await?;
            if self.payments.find_for_order(order.id).await?.is_some() {
                return Err(laravel::abort_with(
                    409,
                    "A payment record already exists for this order.",
                ));
            }
            let amount = order.total_amount.round(2);

            self.payments
                .create(order.id, order.payment_method, amount, comments.unwrap_or_default())
                .await
        })
        .await
    }
}

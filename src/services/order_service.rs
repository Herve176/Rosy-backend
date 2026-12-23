use crate::models::Order;
use crate::repositories::cart_repository::CartRepository;
use crate::repositories::order_repository::OrderRepository;

pub struct OrderService<O, C> {
    orders: O,
    carts: C,
}

impl<O: OrderRepository, C: CartRepository> OrderService<O, C> {
    pub fn new(orders: O, carts: C) -> Self {
        Self { orders, carts }
    }

    pub async fn list(&self, user_id: u64) -> laravel::Result<Vec<Order>> {
        self.orders.list_for_user(user_id).await
    }

    pub async fn get(&self, user_id: u64, id: u64) -> laravel::Result<Order> {
        self.orders.find_for_user(user_id, id).await
    }

    pub async fn create(
        &self,
        user_id: u64,
        cart_id: u64,
        payment_method: String,
        notes: Option<String>,
    ) -> laravel::Result<Order> {
        let cart = self.carts.find_for_user(user_id, cart_id).await?;
        let total_amount = cart
            .total_price
            .to_f64()
            .ok_or_else(|| laravel::abort_with(422, "Cart total is too large."))?;

        self.orders
            .create(user_id, cart_id, payment_method, total_amount, notes)
            .await
    }
}

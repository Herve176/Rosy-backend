use laravel::numeric::Decimal;

use crate::models::Order;
use crate::repositories::article_repository::ArticleRepository;
use crate::repositories::cart_repository::CartRepository;
use crate::repositories::order_repository::OrderRepository;

pub struct OrderService<O, C, A> {
    orders: O,
    carts: C,
    articles: A,
}

impl<O: OrderRepository, C: CartRepository, A: ArticleRepository> OrderService<O, C, A> {
    pub fn new(orders: O, carts: C, articles: A) -> Self {
        Self {
            orders,
            carts,
            articles,
        }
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
        laravel::db::transaction(async |_| {
            let cart = self.carts.find_for_user(user_id, cart_id).await?;
            if cart.quantity <= 0 {
                return Err(laravel::abort_with(422, "Quantity must be greater than zero."));
            }
            if self.orders.find_for_cart(cart.id).await?.is_some() {
                return Err(laravel::abort_with(409, "This cart has already been ordered."));
            }
            let article = self.articles.find_by_id(cart.article_id).await?;
            let total_amount = article.price * Decimal::from(cart.quantity);
            self.carts
                .update(user_id, cart.id, cart.article_id, cart.quantity, total_amount.clone())
                .await?;

            self.orders
                .create(user_id, cart_id, payment_method, total_amount, notes)
                .await
        })
        .await
    }
}

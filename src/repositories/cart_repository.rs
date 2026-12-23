use std::future::Future;

use laravel::OrAbort;
use laravel::model::{create, update};
use laravel::numeric::Decimal;

use crate::models::Cart;

pub trait CartRepository {
    fn list_for_user(&self, user_id: u64) -> impl Future<Output = laravel::Result<Vec<Cart>>> + Send;
    fn find_for_user(&self, user_id: u64, id: u64) -> impl Future<Output = laravel::Result<Cart>> + Send;
    fn create(
        &self,
        user_id: u64,
        article_id: u64,
        quantity: i32,
        total_price: Decimal,
    ) -> impl Future<Output = laravel::Result<Cart>> + Send;
    fn update(
        &self,
        user_id: u64,
        id: u64,
        article_id: u64,
        quantity: i32,
        total_price: Decimal,
    ) -> impl Future<Output = laravel::Result<Cart>> + Send;
    fn delete(&self, user_id: u64, id: u64) -> impl Future<Output = laravel::Result<()>> + Send;
}

pub struct MySqlCartRepository;

impl CartRepository for MySqlCartRepository {
    async fn list_for_user(&self, user_id: u64) -> laravel::Result<Vec<Cart>> {
        Cart::query()
            .filter(Cart::user_id.eq(user_id))
            .order_by(Cart::id.desc())
            .get()
            .await
    }

    async fn find_for_user(&self, user_id: u64, id: u64) -> laravel::Result<Cart> {
        Cart::query()
            .filter(Cart::user_id.eq(user_id) & Cart::id.eq(id))
            .first()
            .await?
            .or_abort(404)
    }

    async fn create(
        &self,
        user_id: u64,
        article_id: u64,
        quantity: i32,
        total_price: Decimal,
    ) -> laravel::Result<Cart> {
        create!(Cart {
            user_id,
            article_id,
            quantity,
            total_price,
        })
        .await
    }

    async fn update(
        &self,
        user_id: u64,
        id: u64,
        article_id: u64,
        quantity: i32,
        total_price: Decimal,
    ) -> laravel::Result<Cart> {
        let mut cart = self.find_for_user(user_id, id).await?;
        update!(cart {
            article_id,
            quantity,
            total_price,
        })
        .await?;
        Ok(cart)
    }

    async fn delete(&self, user_id: u64, id: u64) -> laravel::Result<()> {
        self.find_for_user(user_id, id).await?.delete().await?;
        Ok(())
    }
}

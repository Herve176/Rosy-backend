use laravel::numeric::Decimal;

use crate::models::Cart;
use crate::repositories::article_repository::ArticleRepository;
use crate::repositories::cart_repository::CartRepository;

pub struct CartService<R, A> {
    repo: R,
    articles: A,
}

impl<R: CartRepository, A: ArticleRepository> CartService<R, A> {
    pub fn new(repo: R, articles: A) -> Self {
        Self { repo, articles }
    }

    pub async fn list(&self, user_id: u64) -> laravel::Result<Vec<Cart>> {
        self.repo.list_for_user(user_id).await
    }

    pub async fn get(&self, user_id: u64, id: u64) -> laravel::Result<Cart> {
        self.repo.find_for_user(user_id, id).await
    }

    pub async fn create(&self, user_id: u64, article_id: u64, quantity: i32) -> laravel::Result<Cart> {
        validate_quantity(quantity)?;
        let total_price = self.total_price(article_id, quantity).await?;
        self.repo.create(user_id, article_id, quantity, total_price).await
    }

    pub async fn update(
        &self,
        user_id: u64,
        id: u64,
        article_id: Option<u64>,
        quantity: Option<i32>,
    ) -> laravel::Result<Cart> {
        let cart = self.repo.find_for_user(user_id, id).await?;
        let article_id = article_id.unwrap_or(cart.article_id);
        let quantity = quantity.unwrap_or(cart.quantity);
        validate_quantity(quantity)?;
        let total_price = self.total_price(article_id, quantity).await?;

        self.repo.update(user_id, id, article_id, quantity, total_price).await
    }

    pub async fn delete(&self, user_id: u64, id: u64) -> laravel::Result<()> {
        self.repo.delete(user_id, id).await
    }

    async fn total_price(&self, article_id: u64, quantity: i32) -> laravel::Result<Decimal> {
        let article = self.articles.find_by_id(article_id).await?;
        Ok(article.price * Decimal::from(quantity))
    }
}

fn validate_quantity(quantity: i32) -> laravel::Result<()> {
    if quantity <= 0 {
        return Err(laravel::abort_with(422, "Quantity must be greater than zero."));
    }

    Ok(())
}

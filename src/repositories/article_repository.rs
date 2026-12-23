// src/repositories/article_repository.rs
use std::future::Future;

use laravel::model::create;
use laravel::numeric::Decimal;

use crate::models::Article;

pub struct NewArticle {
    pub user_id: u64,
    pub name: String,
    pub description: String,
    pub price: Decimal,
    pub image_url: Option<String>,
}

pub trait ArticleRepository {
    fn list_all(&self) -> impl Future<Output = laravel::Result<Vec<Article>>> + Send;
    fn find_by_id(&self, id: u64) -> impl Future<Output = laravel::Result<Article>> + Send;
    fn insert(&self, input: NewArticle) -> impl Future<Output = laravel::Result<Article>> + Send;
}

pub struct MySqlArticleRepository;

impl ArticleRepository for MySqlArticleRepository {
    async fn list_all(&self) -> laravel::Result<Vec<Article>> {
        Article::query().order_by(Article::id.desc()).get().await
    }

    async fn find_by_id(&self, id: u64) -> laravel::Result<Article> {
        Article::find_or_fail(id).await
    }

    async fn insert(&self, input: NewArticle) -> laravel::Result<Article> {
        create!(Article {
            user_id: input.user_id,
            name: input.name,
            description: input.description,
            price: input.price,
            image_url: input.image_url,
        })
        .await
    }
}

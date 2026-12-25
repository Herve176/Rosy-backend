// src/repositories/article_repository.rs
use std::future::Future;

use laravel::model::{Fill, create, update};
use laravel::numeric::Decimal;
use laravel::validation::Sometimes;

use crate::models::Article;

pub struct NewArticle {
    pub user_id: u64,
    pub name: String,
    pub description: String,
    pub price: Decimal,
    pub image_url: Option<String>,
}

#[derive(Fill)]
#[fills(Article)]
pub struct ArticleChanges {
    pub name: Sometimes<String>,
    pub description: Sometimes<String>,
    pub price: Sometimes<Decimal>,
    pub image_url: Sometimes<Option<String>>,
}

pub trait ArticleRepository {
    fn list_all(&self) -> impl Future<Output = laravel::Result<Vec<Article>>> + Send;
    fn find_by_id(&self, id: u64) -> impl Future<Output = laravel::Result<Article>> + Send;
    fn insert(&self, input: NewArticle) -> impl Future<Output = laravel::Result<Article>> + Send;
    fn update_by_id(&self, id: u64, input: ArticleChanges) -> impl Future<Output = laravel::Result<Article>> + Send;
    fn delete_by_id(&self, id: u64) -> impl Future<Output = laravel::Result<()>> + Send;
}

pub struct MySqlArticleRepository;

impl ArticleRepository for MySqlArticleRepository {
    async fn list_all(&self) -> laravel::Result<Vec<Article>> {
        Article::query()
            .with(Article::images)
            .order_by(Article::id.desc())
            .get()
            .await
    }

    async fn find_by_id(&self, id: u64) -> laravel::Result<Article> {
        Article::query().with(Article::images).find_or_fail(id).await
    }

    async fn insert(&self, input: NewArticle) -> laravel::Result<Article> {
        let article = create!(Article {
            user_id: input.user_id,
            name: input.name,
            description: input.description,
            price: input.price,
            image_url: input.image_url,
        })
        .await?;
        self.find_by_id(article.id).await
    }

    async fn update_by_id(&self, id: u64, input: ArticleChanges) -> laravel::Result<Article> {
        let mut article = Article::find_or_fail(id).await?;
        update!(article { ..input }).await?;
        self.find_by_id(article.id).await
    }

    async fn delete_by_id(&self, id: u64) -> laravel::Result<()> {
        Article::find_or_fail(id).await?.delete().await
    }
}

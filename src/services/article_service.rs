// src/services/article_service.rs
use laravel::numeric::Decimal;
use laravel::validation::Sometimes;

use crate::models::Article;
use crate::repositories::article_repository::{ArticleChanges, ArticleRepository, NewArticle};

pub struct ArticleService<R> {
    repo: R,
}

impl<R: ArticleRepository> ArticleService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub async fn list(&self) -> laravel::Result<Vec<Article>> {
        self.repo.list_all().await
    }

    pub async fn get(&self, id: u64) -> laravel::Result<Article> {
        self.repo.find_by_id(id).await
    }

    pub async fn create(
        &self,
        user_id: u64,
        name: String,
        description: String,
        price: Decimal,
        image_url: Option<String>,
    ) -> laravel::Result<Article> {
        let clean_name = name.trim().to_string();

        self.repo
            .insert(NewArticle {
                user_id,
                name: clean_name,
                description,
                price,
                image_url,
            })
            .await
    }

    pub async fn update(&self, id: u64, input: ArticleChanges) -> laravel::Result<Article> {
        let ArticleChanges {
            user_id,
            name,
            description,
            price,
            image_url,
        } = input;
        let name = match name {
            Sometimes::Missing => Sometimes::Missing,
            Sometimes::Present(name) => Sometimes::Present(name.trim().to_owned()),
        };

        self.repo
            .update_by_id(
                id,
                ArticleChanges {
                    user_id,
                    name,
                    description,
                    price,
                    image_url,
                },
            )
            .await
    }

    pub async fn delete(&self, id: u64) -> laravel::Result<()> {
        self.repo.delete_by_id(id).await
    }
}

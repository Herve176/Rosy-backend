use laravel::http::UploadedFile;
use laravel::numeric::Decimal;
use laravel::validation::Sometimes;

use crate::models::Article;
use crate::repositories::article_repository::{ArticleChanges, ArticleRepository, NewArticle};
use crate::services::article_image_service;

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
        self.repo
            .insert(NewArticle {
                user_id,
                name: name.trim().to_owned(),
                description,
                price,
                image_url,
            })
            .await
    }

    pub async fn update(&self, id: u64, input: ArticleChanges) -> laravel::Result<Article> {
        let ArticleChanges {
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
                    name,
                    description,
                    price,
                    image_url,
                },
            )
            .await
    }

    pub async fn upload_image(&self, id: u64, file: UploadedFile) -> laravel::Result<Article> {
        let previous = self.repo.find_by_id(id).await?;
        let images = article_image_service::list(id).await?;
        article_image_service::upload_primary(id, file).await?;
        if images.iter().all(|image| !image.is_primary)
            && let Some(url) = previous.image_url.as_deref()
        {
            article_image_service::remove_url_file(url).await?;
        }
        self.repo.find_by_id(id).await
    }

    pub async fn delete_image(&self, id: u64) -> laravel::Result<Article> {
        let previous = self.repo.find_by_id(id).await?;
        let images = article_image_service::list(id).await?;
        if images.iter().any(|image| image.is_primary) {
            article_image_service::delete_primary(id).await?;
        } else {
            self.repo
                .update_by_id(
                    id,
                    ArticleChanges {
                        name: Sometimes::Missing,
                        description: Sometimes::Missing,
                        price: Sometimes::Missing,
                        image_url: Sometimes::Present(None),
                    },
                )
                .await?;
        }
        if let Some(url) = previous.image_url.as_deref() {
            article_image_service::remove_url_file(url).await?;
        }
        self.repo.find_by_id(id).await
    }

    pub async fn delete(&self, id: u64) -> laravel::Result<()> {
        let article = self.repo.find_by_id(id).await?;
        let images = article_image_service::delete_article_images(id).await?;
        self.repo.delete_by_id(id).await?;
        article_image_service::remove_files(&images).await?;
        if let Some(url) = article.image_url.as_deref() {
            article_image_service::remove_url_file(url).await?;
        }
        Ok(())
    }
}

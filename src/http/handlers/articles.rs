// src/http/handlers/articles.rs
use laravel::http::NoContent;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Article;
use crate::models::User;
use crate::repositories::article_repository::{ArticleChanges, MySqlArticleRepository};
use crate::services::article_service::ArticleService;

#[laravel::input]
#[validate(anyone)]
pub struct StoreArticle {
    #[validate(required, exists(User::id))]
    pub user_id: u64,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, decimal(2), min_value(0))]
    pub price: Decimal,
    pub image_url: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PatchArticle {
    #[validate(required, exists(User::id))]
    pub user_id: Sometimes<u64>,
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required)]
    pub description: Sometimes<String>,
    #[validate(required, decimal(2), min_value(0))]
    pub price: Sometimes<Decimal>,
    pub image_url: Sometimes<Option<String>>,
}

fn service() -> ArticleService<MySqlArticleRepository> {
    ArticleService::new(MySqlArticleRepository)
}

pub async fn index() -> laravel::Result<Json<Vec<Article>>> {
    let articles = service().list().await?;
    Ok(Json(articles))
}

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Json<Article>> {
    let article = service().get(id).await?;
    Ok(Json(article))
}

pub async fn store(Valid(input): Valid<StoreArticle>) -> laravel::Result<Json<Article>> {
    let article = service()
        .create(
            input.user_id,
            input.name,
            input.description,
            input.price,
            input.image_url,
        )
        .await?;

    Ok(Json(article))
}

pub async fn replace(Params(id): Params<u64>, Valid(input): Valid<StoreArticle>) -> laravel::Result<Json<Article>> {
    let article = service()
        .update(
            id,
            ArticleChanges {
                user_id: Sometimes::Present(input.user_id),
                name: Sometimes::Present(input.name),
                description: Sometimes::Present(input.description),
                price: Sometimes::Present(input.price),
                image_url: Sometimes::Present(input.image_url),
            },
        )
        .await?;

    Ok(Json(article))
}

pub async fn update(Params(id): Params<u64>, Valid(input): Valid<PatchArticle>) -> laravel::Result<Json<Article>> {
    let article = service()
        .update(
            id,
            ArticleChanges {
                user_id: input.user_id,
                name: input.name,
                description: input.description,
                price: input.price,
                image_url: input.image_url,
            },
        )
        .await?;

    Ok(Json(article))
}

pub async fn destroy(Params(id): Params<u64>) -> laravel::Result<NoContent> {
    service().delete(id).await?;
    Ok(NoContent)
}

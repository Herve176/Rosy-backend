use crate::models::Article;
use crate::models::ArticleImage;
use crate::models::User;
use crate::repositories::article_repository::{ArticleChanges, MySqlArticleRepository};
use crate::services::article_service::ArticleService;
use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::http::UploadedFile;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::Sometimes;

#[laravel::input]
#[validate(anyone)]
pub struct StoreArticle {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub description: String,
    #[validate(required, decimal(2), min_value(0))]
    pub price: Decimal,
    #[validate(max_length(255))]
    pub image_url: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PatchArticle {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required)]
    pub description: Sometimes<String>,
    #[validate(required, decimal(2), min_value(0))]
    pub price: Sometimes<Decimal>,
    #[validate(max_length(255))]
    pub image_url: Sometimes<Option<String>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UploadArticleImage {
    #[validate(required, image)]
    pub image: UploadedFile,
}

#[laravel::input]
#[validate(anyone)]
pub struct ReorderArticleImages {
    #[validate(required)]
    pub image_ids: Vec<u64>,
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

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StoreArticle>) -> laravel::Result<Json<Article>> {
    let article = service()
        .create(user.id, input.name, input.description, input.price, input.image_url)
        .await?;

    Ok(Json(article))
}

pub async fn replace(Params(id): Params<u64>, Valid(input): Valid<StoreArticle>) -> laravel::Result<Json<Article>> {
    let article = service()
        .update(
            id,
            ArticleChanges {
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

pub async fn upload_image(
    Params(id): Params<u64>,
    Valid(input): Valid<UploadArticleImage>,
) -> laravel::Result<Json<Article>> {
    Ok(Json(service().upload_image(id, input.image).await?))
}

pub async fn delete_image(Params(id): Params<u64>) -> laravel::Result<Json<Article>> {
    Ok(Json(service().delete_image(id).await?))
}

pub async fn images(Params(id): Params<u64>) -> laravel::Result<Json<Vec<ArticleImage>>> {
    Ok(Json(crate::services::article_image_service::list(id).await?))
}

pub async fn upload_gallery_image(
    Params(id): Params<u64>,
    Valid(input): Valid<UploadArticleImage>,
) -> laravel::Result<Json<ArticleImage>> {
    Ok(Json(
        crate::services::article_image_service::upload(id, input.image).await?,
    ))
}

pub async fn replace_gallery_image(
    Params((id, image_id)): Params<(u64, u64)>,
    Valid(input): Valid<UploadArticleImage>,
) -> laravel::Result<Json<ArticleImage>> {
    Ok(Json(
        crate::services::article_image_service::replace(id, image_id, input.image).await?,
    ))
}

pub async fn delete_gallery_image(Params((id, image_id)): Params<(u64, u64)>) -> laravel::Result<NoContent> {
    crate::services::article_image_service::delete(id, image_id).await?;
    Ok(NoContent)
}

pub async fn set_primary_image(Params((id, image_id)): Params<(u64, u64)>) -> laravel::Result<Json<ArticleImage>> {
    Ok(Json(
        crate::services::article_image_service::set_primary(id, image_id).await?,
    ))
}

pub async fn reorder_images(
    Params(id): Params<u64>,
    Valid(input): Valid<ReorderArticleImages>,
) -> laravel::Result<Json<Vec<ArticleImage>>> {
    Ok(Json(
        crate::services::article_image_service::reorder(id, input.image_ids).await?,
    ))
}

pub async fn show_image(Params(filename): Params<String>) -> laravel::Result<laravel::http::File> {
    let path = crate::services::article_image_service::file_path(&filename)?;
    let content_type = match filename.rsplit_once('.').map(|(_, extension)| extension) {
        Some("jpg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        _ => return Err(laravel::abort_with(404, "Not found.")),
    };
    Ok(laravel::http::File::new(path).content_type(content_type))
}

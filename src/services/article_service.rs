// src/services/article_service.rs
use std::collections::HashSet;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use image::ImageReader;
use laravel::http::UploadedFile;
use laravel::numeric::Decimal;
use laravel::validation::Sometimes;
use tokio::fs;

use crate::config::product_images::ProductImages;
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
        let app_config = laravel::config();
        let config = app_config.section::<ProductImages>();
        let bytes = validate_image(&file, config).await?;
        let extension = image_extension(file.content_type()).ok_or_else(invalid_image)?;
        let filename = format!("{}.{extension}", laravel::str::uuid());
        let path = PathBuf::from(&config.storage_path).join(&filename);
        let url = format!("{}/api/images/products/{filename}", public_base_url(config)?);
        fs::create_dir_all(&config.storage_path).await?;
        if let Err(error) = fs::write(&path, bytes).await {
            if let Err(cleanup_error) = fs::remove_file(&path).await
                && cleanup_error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::error!(%cleanup_error, "failed to remove partial product image upload");
            }
            return Err(error.into());
        }

        let updated = self
            .repo
            .update_by_id(
                id,
                ArticleChanges {
                    name: Sometimes::Missing,
                    description: Sometimes::Missing,
                    price: Sometimes::Missing,
                    image_url: Sometimes::Present(Some(url)),
                },
            )
            .await;

        let updated = match updated {
            Ok(article) => article,
            Err(error) => {
                if let Err(cleanup_error) = fs::remove_file(&path).await {
                    tracing::error!(%cleanup_error, "failed to remove product image after article update failed");
                }
                return Err(error);
            }
        };

        self.cleanup_specific_image(&config.storage_path, managed_filename(previous.image_url.as_deref()))
            .await?;
        self.cleanup_orphaned_images(&config.storage_path).await?;
        Ok(updated)
    }

    pub async fn delete_image(&self, id: u64) -> laravel::Result<Article> {
        let previous = self.repo.find_by_id(id).await?;
        let app_config = laravel::config();
        let config = app_config.section::<ProductImages>();
        let article = self
            .repo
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

        self.cleanup_specific_image(&config.storage_path, managed_filename(previous.image_url.as_deref()))
            .await?;
        self.cleanup_orphaned_images(&config.storage_path).await?;
        Ok(article)
    }

    pub async fn delete(&self, id: u64) -> laravel::Result<()> {
        let article = self.repo.find_by_id(id).await?;
        self.repo.delete_by_id(id).await?;
        let app_config = laravel::config();
        let config = app_config.section::<ProductImages>();
        self.cleanup_specific_image(&config.storage_path, managed_filename(article.image_url.as_deref()))
            .await?;
        self.cleanup_orphaned_images(&config.storage_path).await
    }

    async fn cleanup_specific_image(&self, directory: &str, filename: Option<String>) -> laravel::Result<()> {
        let Some(filename) = filename else {
            return Ok(());
        };
        let still_referenced = self
            .repo
            .list_all()
            .await?
            .iter()
            .filter_map(|article| managed_filename(article.image_url.as_deref()))
            .any(|referenced| referenced == filename);
        if !still_referenced {
            remove_if_present(PathBuf::from(directory).join(filename)).await?;
        }

        Ok(())
    }

    async fn cleanup_orphaned_images(&self, directory: &str) -> laravel::Result<()> {
        let referenced: HashSet<String> = self
            .repo
            .list_all()
            .await?
            .iter()
            .filter_map(|article| managed_filename(article.image_url.as_deref()))
            .collect();
        let mut entries = match fs::read_dir(directory).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        };

        while let Some(entry) = entries.next_entry().await? {
            let Some(filename) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !is_managed_filename(&filename) || referenced.contains(&filename) || !entry.file_type().await?.is_file()
            {
                continue;
            }
            let modified = entry.metadata().await?.modified()?;
            let stale = SystemTime::now()
                .duration_since(modified)
                .is_ok_and(|age| age >= Duration::from_secs(24 * 60 * 60));
            if stale {
                remove_if_present(entry.path()).await?;
            }
        }

        Ok(())
    }
}

async fn remove_if_present(path: PathBuf) -> laravel::Result<()> {
    match fs::remove_file(path).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

async fn validate_image(file: &UploadedFile, config: &ProductImages) -> laravel::Result<Vec<u8>> {
    let max_size = config
        .max_size_mb
        .checked_mul(1024 * 1024)
        .filter(|size| *size > 0 && *size <= 16 * 1024 * 1024)
        .ok_or_else(|| {
            laravel::abort_with(
                500,
                "Product image size configuration must be between 1 byte and 16 MB.",
            )
        })?;
    if file.size() > max_size {
        return Err(laravel::abort_with(
            413,
            "Product image exceeds the configured size limit.",
        ));
    }
    if image_extension(file.content_type()).is_none() {
        return Err(invalid_image());
    }
    if config.max_width == 0 || config.max_height == 0 {
        return Err(laravel::abort_with(
            500,
            "Product image dimension limits must be greater than zero.",
        ));
    }

    let bytes = file.bytes().await?;
    let reader = ImageReader::new(Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|_| invalid_image())?;
    let format = reader.format().ok_or_else(invalid_image)?;
    let (width, height) = reader.into_dimensions().map_err(|_| invalid_image())?;
    if width > config.max_width || height > config.max_height {
        return Err(laravel::abort_with(
            422,
            "Product image dimensions exceed the configured limits.",
        ));
    }

    image::load_from_memory_with_format(&bytes, format).map_err(|_| invalid_image())?;
    Ok(bytes)
}

fn image_extension(content_type: Option<&str>) -> Option<&'static str> {
    match content_type {
        Some("image/jpeg") => Some("jpg"),
        Some("image/png") => Some("png"),
        Some("image/webp") => Some("webp"),
        _ => None,
    }
}

fn invalid_image() -> laravel::Error {
    laravel::abort_with(422, "Upload a valid JPEG, PNG, or WebP image.")
}

fn public_base_url(config: &ProductImages) -> laravel::Result<String> {
    let base = url::Url::parse(&config.public_base_url)
        .map_err(|_| laravel::abort_with(500, "PUBLIC_BASE_URL must be a valid origin."))?;
    let local = matches!(base.host_str(), Some("localhost" | "127.0.0.1" | "::1"));
    if base.username() != ""
        || base.password().is_some()
        || base.path() != "/"
        || base.query().is_some()
        || base.fragment().is_some()
        || base.origin().ascii_serialization() == "null"
        || (base.scheme() != "https" && !(local && base.scheme() == "http"))
    {
        return Err(laravel::abort_with(500, "PUBLIC_BASE_URL must be an HTTPS origin."));
    }

    Ok(base.origin().ascii_serialization())
}

fn managed_filename(url: Option<&str>) -> Option<String> {
    let url = url::Url::parse(url?).ok()?;
    let filename = url.path().strip_prefix("/api/images/products/")?;
    if filename.contains('/') || !is_managed_filename(filename) {
        return None;
    }
    Some(filename.to_owned())
}

pub fn is_product_image_filename(filename: &str) -> bool {
    is_managed_filename(filename)
}

fn is_managed_filename(filename: &str) -> bool {
    let Some((id, extension)) = filename.rsplit_once('.') else {
        return false;
    };
    matches!(extension, "jpg" | "png" | "webp")
        && id.len() == 36
        && id.chars().enumerate().all(|(index, ch)| {
            if [8, 13, 18, 23].contains(&index) {
                ch == '-'
            } else {
                ch.is_ascii_hexdigit()
            }
        })
}

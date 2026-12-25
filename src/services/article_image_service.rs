use std::io::Cursor;
use std::path::PathBuf;
use std::sync::LazyLock;

use image::{DynamicImage, GenericImageView, ImageDecoder, ImageReader, Limits};
use image_webp::{ColorType, EncoderParams, WebPEncoder};
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use tokio::sync::{Mutex, Semaphore};

use crate::config::product_images::ProductImages;
use crate::models::{Article, ArticleImage};
use crate::services::product_image_storage::{LocalProductImageStorage, ProductImageStorage};

static IMAGE_PROCESSING: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(2));
static IMAGE_WRITES: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
struct ProcessedImage {
    image: Vec<u8>,
    thumbnail: Vec<u8>,
    width: u32,
    height: u32,
}

pub async fn list(article_id: u64) -> laravel::Result<Vec<ArticleImage>> {
    Article::find_or_fail(article_id).await?;
    ArticleImage::query()
        .filter(ArticleImage::article_id.eq(article_id))
        .order_by(ArticleImage::sort_order.asc())
        .order_by(ArticleImage::id.asc())
        .get()
        .await
}

pub async fn upload(article_id: u64, file: UploadedFile) -> laravel::Result<ArticleImage> {
    upload_inner(article_id, None, file).await
}

pub async fn replace(article_id: u64, image_id: u64, file: UploadedFile) -> laravel::Result<ArticleImage> {
    upload_inner(article_id, Some(image_id), file).await
}

pub async fn upload_primary(article_id: u64, file: UploadedFile) -> laravel::Result<ArticleImage> {
    let images = list(article_id).await?;
    if let Some(primary) = images.iter().find(|image| image.is_primary) {
        replace(article_id, primary.id, file).await
    } else {
        upload(article_id, file).await
    }
}

async fn upload_inner(article_id: u64, replace_id: Option<u64>, file: UploadedFile) -> laravel::Result<ArticleImage> {
    let article = Article::find_or_fail(article_id).await?;
    let config = product_images_config();
    let max_size = config.max_size_mb.saturating_mul(1024 * 1024);
    if file.size() > max_size {
        return Err(laravel::abort_with(
            413,
            "Product image exceeds the configured size limit.",
        ));
    }
    if config.max_size_mb == 0 || config.max_size_mb > 16 {
        return Err(laravel::abort_with(500, "Invalid product image size configuration."));
    }

    let input = file.bytes().await?;
    if input.len() as u64 > max_size {
        return Err(laravel::abort_with(
            413,
            "Product image exceeds the configured size limit.",
        ));
    }
    let permit = IMAGE_PROCESSING
        .acquire()
        .await
        .map_err(|_| laravel::abort_with(500, "Image processing is unavailable."))?;
    let worker_config = config.clone();
    let processed = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        optimize_image(&input, &worker_config)
    })
    .await
    .map_err(|_| laravel::abort_with(500, "Image processing failed."))??;

    let _write_guard = IMAGE_WRITES.lock().await;
    let images = ArticleImage::query()
        .filter(ArticleImage::article_id.eq(article_id))
        .order_by(ArticleImage::sort_order.asc())
        .order_by(ArticleImage::id.asc())
        .get()
        .await?;
    let replaced = if let Some(id) = replace_id {
        Some(
            images
                .iter()
                .find(|image| image.id == id)
                .cloned()
                .ok_or_else(|| laravel::abort_with(404, "Product image not found."))?,
        )
    } else {
        None
    };
    if replaced.is_none() && images.len() >= config.max_count {
        return Err(laravel::abort_with(
            422,
            "This product already has the maximum number of images.",
        ));
    }

    let storage = LocalProductImageStorage::new(&config.storage_path);
    let (path, thumbnail_path) = new_image_paths();
    let url = product_image_url(&config, &path)?;
    let thumbnail_url = product_image_url(&config, &thumbnail_path)?;
    let used_bytes = storage_usage(&storage, &config.storage_path).await?;
    let new_size = processed.image.len() as u64 + processed.thumbnail.len() as u64;
    let replaced_size = replaced.as_ref().map_or(0, |image| image.size_bytes.max(0) as u64);
    let max_storage = config.max_storage_mb.saturating_mul(1024 * 1024);
    if used_bytes.saturating_sub(replaced_size).saturating_add(new_size) > max_storage {
        return Err(laravel::abort_with(
            413,
            "Product image storage has reached its configured limit.",
        ));
    }

    if let Err(error) = storage.write(&path, processed.image.clone()).await {
        return Err(error.into());
    }
    if let Err(error) = storage.write(&thumbnail_path, processed.thumbnail.clone()).await {
        if let Err(cleanup_error) = storage.remove(&path).await {
            tracing::error!(%cleanup_error, "failed to remove product image after thumbnail write failed");
        }
        return Err(error.into());
    }

    let is_primary = replaced
        .as_ref()
        .map(|image| image.is_primary)
        .unwrap_or(!images.iter().any(|image| image.is_primary));
    let sort_order = replaced
        .as_ref()
        .map(|image| image.sort_order)
        .unwrap_or(images.len() as i64);
    let size_bytes = new_size.min(i64::MAX as u64) as i64;

    let result = laravel::db::transaction(async |_| {
        let image = if let Some(old) = &replaced {
            let mut image = ArticleImage::find_or_fail(old.id).await?;
            update!(image {
                path: path.clone(),
                thumbnail_path: thumbnail_path.clone(),
                url: url.clone(),
                thumbnail_url: thumbnail_url.clone(),
                width: i64::from(processed.width),
                height: i64::from(processed.height),
                size_bytes,
            })
            .await?;
            image
        } else {
            create!(ArticleImage {
                article_id,
                path: path.clone(),
                thumbnail_path: thumbnail_path.clone(),
                url: url.clone(),
                thumbnail_url: thumbnail_url.clone(),
                is_primary,
                sort_order,
                width: i64::from(processed.width),
                height: i64::from(processed.height),
                size_bytes,
            })
            .await?
        };
        if is_primary {
            let mut article = Article::find_or_fail(article.id).await?;
            update!(article {
                image_url: Some(url.clone())
            })
            .await?;
        }
        Ok(image)
    })
    .await;

    let image = match result {
        Ok(image) => image,
        Err(error) => {
            cleanup_files(&storage, [&path, &thumbnail_path]).await;
            return Err(error);
        }
    };

    if let Some(old) = replaced {
        if old.path != path {
            storage.remove(&old.path).await?;
            storage.remove(&old.thumbnail_path).await?;
        }
    }
    Ok(image)
}

pub async fn set_primary(article_id: u64, image_id: u64) -> laravel::Result<ArticleImage> {
    let _write_guard = IMAGE_WRITES.lock().await;
    let images = list(article_id).await?;
    if !images.iter().any(|image| image.id == image_id) {
        return Err(laravel::abort_with(404, "Product image not found."));
    }

    let selected = laravel::db::transaction(async |_| {
        for mut image in images {
            update!(image {
                is_primary: image.id == image_id
            })
            .await?;
        }
        let image = ArticleImage::find_or_fail(image_id).await?;
        let mut article = Article::find_or_fail(article_id).await?;
        update!(article {
            image_url: Some(image.url.clone())
        })
        .await?;
        Ok(image)
    })
    .await?;
    Ok(selected)
}

pub async fn reorder(article_id: u64, image_ids: Vec<u64>) -> laravel::Result<Vec<ArticleImage>> {
    let _write_guard = IMAGE_WRITES.lock().await;
    let images = list(article_id).await?;
    if image_ids.len() != images.len()
        || image_ids.iter().collect::<std::collections::HashSet<_>>().len() != image_ids.len()
        || image_ids.iter().any(|id| !images.iter().any(|image| image.id == *id))
    {
        return Err(laravel::abort_with(422, "Provide every product image ID exactly once."));
    }

    laravel::db::transaction(async |_| {
        for (sort_order, id) in image_ids.iter().enumerate() {
            let mut image = images
                .iter()
                .find(|image| image.id == *id)
                .cloned()
                .ok_or_else(|| laravel::abort_with(404, "Product image not found."))?;
            update!(image {
                sort_order: sort_order as i64
            })
            .await?;
        }
        list(article_id).await
    })
    .await
}

pub async fn delete(article_id: u64, image_id: u64) -> laravel::Result<()> {
    let _write_guard = IMAGE_WRITES.lock().await;
    let mut images = list(article_id).await?;
    let position = images
        .iter()
        .position(|image| image.id == image_id)
        .ok_or_else(|| laravel::abort_with(404, "Product image not found."))?;
    let deleted = images.remove(position);
    let was_primary = deleted.is_primary;
    let new_primary = if was_primary { images.first().cloned() } else { None };
    let config = product_images_config();

    laravel::db::transaction(async |_| {
        ArticleImage::find_or_fail(image_id).await?.delete().await?;
        if was_primary {
            for image in images.iter().filter(|image| image.is_primary) {
                let mut image = ArticleImage::find_or_fail(image.id).await?;
                update!(image { is_primary: false }).await?;
            }
            if let Some(primary) = &new_primary {
                let mut primary = ArticleImage::find_or_fail(primary.id).await?;
                update!(primary { is_primary: true }).await?;
                let mut article = Article::find_or_fail(article_id).await?;
                update!(article {
                    image_url: Some(primary.url.clone())
                })
                .await?;
            } else {
                let mut article = Article::find_or_fail(article_id).await?;
                update!(article { image_url: None }).await?;
            }
        }
        Ok(())
    })
    .await?;

    let storage = LocalProductImageStorage::new(&config.storage_path);
    storage.remove(&deleted.path).await?;
    storage.remove(&deleted.thumbnail_path).await.map_err(Into::into)
}

pub async fn delete_article_images(article_id: u64) -> laravel::Result<Vec<ArticleImage>> {
    list(article_id).await
}

pub async fn remove_files(images: &[ArticleImage]) -> laravel::Result<()> {
    let config = product_images_config();
    let storage = LocalProductImageStorage::new(&config.storage_path);
    for image in images {
        storage.remove(&image.path).await?;
        storage.remove(&image.thumbnail_path).await?;
    }
    Ok(())
}

pub async fn remove_url_file(url: &str) -> laravel::Result<()> {
    let Ok(parsed) = url::Url::parse(url) else {
        return Ok(());
    };
    let config = product_images_config();
    let expected_origin = url::Url::parse(&config.public_base_url)
        .map_err(|_| laravel::abort_with(500, "PUBLIC_BASE_URL must be a valid origin."))?
        .origin()
        .ascii_serialization();
    if parsed.origin().ascii_serialization() != expected_origin {
        return Ok(());
    }
    let Some(filename) = parsed.path().strip_prefix("/api/images/products/") else {
        return Ok(());
    };
    if filename.contains('/') || !is_product_image_filename(filename) {
        return Ok(());
    }
    let referenced_as_article_image = ArticleImage::query()
        .filter(ArticleImage::path.eq(filename.to_owned()))
        .first()
        .await?
        .is_some()
        || ArticleImage::query()
            .filter(ArticleImage::thumbnail_path.eq(filename.to_owned()))
            .first()
            .await?
            .is_some();
    if Article::query()
        .filter(Article::image_url.eq(Some(url.to_owned())))
        .first()
        .await?
        .is_some()
        || referenced_as_article_image
    {
        return Ok(());
    }
    LocalProductImageStorage::new(config.storage_path)
        .remove(filename)
        .await?;
    Ok(())
}

pub async fn delete_primary(article_id: u64) -> laravel::Result<()> {
    let images = list(article_id).await?;
    if let Some(primary) = images.iter().find(|image| image.is_primary) {
        delete(article_id, primary.id).await
    } else {
        Article::find_or_fail(article_id).await?;
        Ok(())
    }
}

async fn storage_usage(storage: &LocalProductImageStorage, directory: &str) -> laravel::Result<u64> {
    let mut entries = match tokio::fs::read_dir(directory).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error.into()),
    };
    let mut total = 0u64;
    while let Some(entry) = entries.next_entry().await? {
        let Some(key) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if storage.path(&key).is_some() && entry.file_type().await?.is_file() {
            total = total.saturating_add(entry.metadata().await?.len());
        }
    }
    Ok(total)
}

async fn cleanup_files<const N: usize>(storage: &LocalProductImageStorage, keys: [&str; N]) {
    for key in keys {
        if let Err(error) = storage.remove(key).await {
            tracing::error!(%error, "failed to remove product image after database write failed");
        }
    }
}

fn new_image_paths() -> (String, String) {
    let id = laravel::str::uuid().to_string();
    (format!("{id}.webp"), format!("{id}-thumb.webp"))
}

fn product_images_config() -> ProductImages {
    laravel::config().section::<ProductImages>().clone()
}

fn product_image_url(config: &ProductImages, path: &str) -> laravel::Result<String> {
    let base = url::Url::parse(&config.public_base_url)
        .map_err(|_| laravel::abort_with(500, "PUBLIC_BASE_URL must be a valid origin."))?;
    Ok(format!(
        "{}/api/images/products/{path}",
        base.origin().ascii_serialization()
    ))
}

fn optimize_image(bytes: &[u8], config: &ProductImages) -> laravel::Result<ProcessedImage> {
    if bytes.is_empty() || bytes.len() as u64 > config.max_size_mb.saturating_mul(1024 * 1024) {
        return Err(laravel::abort_with(
            413,
            "Product image exceeds the configured size limit.",
        ));
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| invalid_image())?;
    if !matches!(
        reader.format(),
        Some(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP)
    ) {
        return Err(invalid_image());
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(config.max_input_dimension);
    limits.max_image_height = Some(config.max_input_dimension);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);

    let mut decoder = reader.into_decoder().map_err(|_| invalid_image())?;
    let orientation = decoder.orientation().map_err(|_| invalid_image())?;
    let (input_width, input_height) = decoder.dimensions();
    if input_width == 0
        || input_height == 0
        || input_width > config.max_input_dimension
        || input_height > config.max_input_dimension
        || u64::from(input_width).saturating_mul(u64::from(input_height)) > 16_777_216
    {
        return Err(laravel::abort_with(
            422,
            "Product image dimensions exceed the configured limits.",
        ));
    }
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| invalid_image())?;
    image.apply_orientation(orientation);
    let (width, height) = image.dimensions();
    image = image.thumbnail(config.max_dimension, config.max_dimension);
    let thumbnail = image.thumbnail(config.thumbnail_dimension, config.thumbnail_dimension);
    Ok(ProcessedImage {
        width,
        height,
        image: encode_webp(&image, config.webp_quality)?,
        thumbnail: encode_webp(&thumbnail, config.webp_quality)?,
    })
}

fn encode_webp(image: &DynamicImage, quality: u8) -> laravel::Result<Vec<u8>> {
    let rgba = image.to_rgba8();
    let mut output = Vec::new();
    let mut encoder = WebPEncoder::new(&mut output);
    let mut params = EncoderParams::default();
    params.use_lossy = true;
    params.lossy_quality = quality;
    encoder.set_params(params);
    encoder
        .encode(rgba.as_raw(), rgba.width(), rgba.height(), ColorType::Rgba8)
        .map_err(|_| invalid_image())?;
    Ok(output)
}

fn invalid_image() -> laravel::Error {
    laravel::abort_with(422, "Upload a valid JPEG, PNG, or WebP image.")
}

pub fn is_product_image_filename(filename: &str) -> bool {
    let (stem, extension) = match filename.rsplit_once('.') {
        Some(parts) => parts,
        None => return false,
    };
    if !matches!(extension, "jpg" | "png" | "webp") {
        return false;
    }
    let id = stem.strip_suffix("-thumb").unwrap_or(stem);
    let valid_uuid = id.len() == 36
        && id.chars().enumerate().all(|(index, ch)| {
            if [8, 13, 18, 23].contains(&index) {
                ch == '-'
            } else {
                ch.is_ascii_hexdigit()
            }
        });
    valid_uuid
}

pub fn file_path(filename: &str) -> laravel::Result<PathBuf> {
    if !is_product_image_filename(filename) {
        return Err(laravel::abort_with(404, "Not found."));
    }
    let config = product_images_config();
    let storage = LocalProductImageStorage::new(config.storage_path);
    storage
        .path(filename)
        .ok_or_else(|| laravel::abort_with(404, "Not found."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optimized_webp_and_thumbnail_respect_configured_dimensions() {
        let config = ProductImages {
            storage_path: "unused".to_owned(),
            max_size_mb: 5,
            max_count: 8,
            max_input_dimension: 4,
            max_dimension: 2,
            thumbnail_dimension: 1,
            webp_quality: 80,
            max_storage_mb: 2048,
            public_base_url: "https://rosy.example.com".to_owned(),
        };
        let mut source = Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(image::RgbImage::from_pixel(4, 2, image::Rgb([120, 45, 80])))
            .write_to(&mut source, image::ImageFormat::Png)
            .unwrap();

        let output = optimize_image(source.get_ref(), &config).unwrap();
        let image = image::load_from_memory_with_format(&output.image, image::ImageFormat::WebP).unwrap();
        let thumbnail = image::load_from_memory_with_format(&output.thumbnail, image::ImageFormat::WebP).unwrap();

        assert_eq!((output.width, output.height), (4, 2));
        assert_eq!(image.dimensions(), (2, 1));
        assert_eq!(thumbnail.dimensions(), (1, 1));
    }
}

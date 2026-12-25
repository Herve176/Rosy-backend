use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Article;

#[model]
pub struct ArticleImage {
    pub id: u64,
    #[serde(skip_serializing)]
    pub article_id: u64,
    #[serde(skip_serializing)]
    pub path: String,
    #[serde(skip_serializing)]
    pub thumbnail_path: String,
    pub url: String,
    pub thumbnail_url: String,
    pub is_primary: bool,
    pub sort_order: i64,
    #[serde(skip_serializing)]
    pub width: i64,
    #[serde(skip_serializing)]
    pub height: i64,
    #[serde(skip_serializing)]
    pub size_bytes: i64,
    #[serde(skip_serializing)]
    pub created_at: Timestamp,
    #[serde(skip_serializing)]
    pub updated_at: Timestamp,
    #[belongs_to]
    pub article: BelongsTo<Article>,
}

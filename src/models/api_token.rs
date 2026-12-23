use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    pub token_id: String,
    #[serde(skip)]
    pub token_hash: PasswordHash,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

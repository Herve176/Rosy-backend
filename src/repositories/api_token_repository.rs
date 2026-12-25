use std::future::Future;

use laravel::hash::PasswordHash;
use laravel::model::create;
use laravel::time::Timestamp;

use crate::models::ApiToken;

pub trait ApiTokenRepository {
    fn create(
        &self,
        user_id: u64,
        token_id: String,
        token_hash: PasswordHash,
        expires_at: Timestamp,
    ) -> impl Future<Output = laravel::Result<()>> + Send;
    fn find_by_token_id(&self, token_id: String) -> impl Future<Output = laravel::Result<Option<ApiToken>>> + Send;
    fn revoke(&self, user_id: u64, token_id: String) -> impl Future<Output = laravel::Result<()>> + Send;
    fn delete_expired(&self, now: Timestamp) -> impl Future<Output = laravel::Result<()>> + Send;
}

pub struct MySqlApiTokenRepository;

impl ApiTokenRepository for MySqlApiTokenRepository {
    async fn create(
        &self,
        user_id: u64,
        token_id: String,
        token_hash: PasswordHash,
        expires_at: Timestamp,
    ) -> laravel::Result<()> {
        create!(ApiToken {
            user_id,
            token_id,
            token_hash,
            expires_at,
        })
        .await?;
        Ok(())
    }

    async fn find_by_token_id(&self, token_id: String) -> laravel::Result<Option<ApiToken>> {
        ApiToken::query().filter(ApiToken::token_id.eq(token_id)).first().await
    }

    async fn revoke(&self, user_id: u64, token_id: String) -> laravel::Result<()> {
        ApiToken::query()
            .filter(ApiToken::user_id.eq(user_id) & ApiToken::token_id.eq(token_id))
            .delete()
            .await?;
        Ok(())
    }

    async fn delete_expired(&self, now: Timestamp) -> laravel::Result<()> {
        ApiToken::query().filter(ApiToken::expires_at.le(now)).delete().await?;
        Ok(())
    }
}

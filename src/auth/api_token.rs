use laravel::auth::RequestGuard;
use laravel::hash;
use laravel::http::Request;
use laravel::time::Dates;

use crate::models::User;
use crate::repositories::api_token_repository::{ApiTokenRepository, MySqlApiTokenRepository};
use crate::repositories::user_repository::{MySqlUserRepository, UserRepository};

pub struct ApiTokenGuard {
    tokens: MySqlApiTokenRepository,
    users: MySqlUserRepository,
}

impl ApiTokenGuard {
    pub const fn new() -> Self {
        Self {
            tokens: MySqlApiTokenRepository,
            users: MySqlUserRepository,
        }
    }
}

impl RequestGuard for ApiTokenGuard {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some((token_id, secret)) = request.bearer_token().and_then(|token| token.split_once('.')) else {
            return Ok(None);
        };
        let Some(token) = self.tokens.find_by_token_id(token_id.to_owned()).await? else {
            return Ok(None);
        };

        if !token.expires_at.is_future() {
            self.tokens.revoke(token.user_id, token.token_id).await?;
            return Ok(None);
        }

        if !hash::check(secret, &token.token_hash).await {
            return Ok(None);
        }

        self.users.find_by_id(token.user_id).await
    }
}

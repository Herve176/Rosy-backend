use laravel::hash::{self, Password};
use laravel::time::{Dates, ToSpan};
use laravel::validation::Sometimes;

use crate::config::api_tokens::ApiTokenLifetimes;
use crate::models::User;
use crate::repositories::api_token_repository::ApiTokenRepository;
use crate::repositories::user_repository::{NewUser, UserChanges, UserRepository};

pub struct UserService<U, T> {
    users: U,
    tokens: T,
}

impl<U: UserRepository, T: ApiTokenRepository> UserService<U, T> {
    pub fn new(users: U, tokens: T) -> Self {
        Self { users, tokens }
    }

    pub async fn register(&self, name: String, email: String, password: Password) -> laravel::Result<(User, String)> {
        if self.users.find_by_email(email.clone()).await?.is_some() {
            return Err(laravel::abort_with(422, "An account with this email already exists."));
        }

        let user = self.users.create(NewUser { name, email, password }).await?;
        let token = self.issue_token(&user).await?;

        Ok((user, token))
    }

    pub async fn login(&self, email: String, password: Password) -> laravel::Result<(User, String)> {
        let Some(user) = self.users.find_by_email(email).await? else {
            return Err(laravel::abort_with(401, "Invalid email or password."));
        };
        if !hash::check(password.as_ref(), &user.password).await {
            return Err(laravel::abort_with(401, "Invalid email or password."));
        }

        let token = self.issue_token(&user).await?;
        Ok((user, token))
    }

    pub async fn update_profile(&self, user_id: u64, input: UserChanges) -> laravel::Result<User> {
        if let Some(email) = input.email.present()
            && self
                .users
                .find_by_email(email.clone())
                .await?
                .is_some_and(|user| user.id != user_id)
        {
            return Err(laravel::abort_with(422, "An account with this email already exists."));
        }

        let UserChanges { name, email } = input;
        let name = match name {
            Sometimes::Missing => Sometimes::Missing,
            Sometimes::Present(name) => Sometimes::Present(name.trim().to_owned()),
        };

        self.users.update(user_id, UserChanges { name, email }).await
    }

    pub async fn logout(&self, user_id: u64, token_id: String) -> laravel::Result<()> {
        self.tokens.revoke(user_id, token_id).await
    }

    async fn issue_token(&self, user: &User) -> laravel::Result<String> {
        let app_config = laravel::config();
        let lifetimes = app_config.section::<ApiTokenLifetimes>();
        let ttl_hours = if user.is_admin {
            lifetimes.admin_ttl_hours
        } else {
            lifetimes.customer_ttl_hours
        };
        if ttl_hours == 0 {
            return Err(laravel::abort_with(
                500,
                "API token lifetimes must be greater than zero.",
            ));
        }

        self.tokens.delete_expired(laravel::now().timestamp()).await?;

        let token_id = laravel::str::uuid().to_string();
        let secret = laravel::str::random(48);
        let token_hash = hash::make(&secret).await?;
        let expires_at = laravel::now().plus(i64::from(ttl_hours).hours()).timestamp();

        self.tokens
            .create(user.id, token_id.clone(), token_hash, expires_at)
            .await?;

        Ok(format!("{token_id}.{secret}"))
    }
}

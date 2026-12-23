use laravel::auth::{Authenticated, RequestGuard};
use laravel::hash::Password;
use laravel::http::{NoContent, Request};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;

use crate::auth::ApiTokenGuard;
use crate::models::User;
use crate::repositories::api_token_repository::MySqlApiTokenRepository;
use crate::repositories::user_repository::{MySqlUserRepository, UserChanges};
use crate::services::user_service::UserService;

#[laravel::input]
#[validate(anyone)]
pub struct RegisterUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginUser {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(required, email)]
    pub email: Sometimes<String>,
}

#[derive(Serialize)]
pub struct TokenResponse {
    pub user: User,
    pub token: String,
}

fn service() -> UserService<MySqlUserRepository, MySqlApiTokenRepository> {
    UserService::new(MySqlUserRepository, MySqlApiTokenRepository)
}

pub async fn store(Valid(input): Valid<RegisterUser>) -> laravel::Result<Json<TokenResponse>> {
    let (user, token) = service().register(input.name, input.email, input.password).await?;
    Ok(Json(TokenResponse { user, token }))
}

pub async fn login(Valid(input): Valid<LoginUser>) -> laravel::Result<Json<TokenResponse>> {
    let (user, token) = service().login(input.email, input.password).await?;
    Ok(Json(TokenResponse { user, token }))
}

pub async fn show(user: Authenticated<User>) -> Json<User> {
    Json(user.0)
}

pub async fn update(user: Authenticated<User>, Valid(input): Valid<UpdateProfile>) -> laravel::Result<Json<User>> {
    let user = service()
        .update_profile(
            user.id,
            UserChanges {
                name: input.name,
                email: input.email,
            },
        )
        .await?;

    Ok(Json(user))
}

pub async fn logout(request: Request) -> laravel::Result<NoContent> {
    if let Some(user) = ApiTokenGuard::new().user(&request).await? {
        let token_id = request
            .bearer_token()
            .and_then(|token| token.split_once('.').map(|(token_id, _)| token_id.to_owned()))
            .ok_or_else(|| laravel::abort_with(401, "Unauthenticated."))?;
        service().logout(user.id, token_id).await?;
    }

    Ok(NoContent)
}

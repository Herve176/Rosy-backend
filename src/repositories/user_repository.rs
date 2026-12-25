use std::future::Future;

use laravel::hash::Password;
use laravel::model::{Fill, create, update};
use laravel::validation::Sometimes;

use crate::models::User;

pub struct NewUser {
    pub name: String,
    pub email: String,
    pub password: Password,
}

#[derive(Fill)]
#[fills(User)]
pub struct UserChanges {
    pub name: Sometimes<String>,
    pub email: Sometimes<String>,
}

pub trait UserRepository {
    fn create(&self, input: NewUser) -> impl Future<Output = laravel::Result<User>> + Send;
    fn find_by_email(&self, email: String) -> impl Future<Output = laravel::Result<Option<User>>> + Send;
    fn find_by_id(&self, id: u64) -> impl Future<Output = laravel::Result<Option<User>>> + Send;
    fn update(&self, id: u64, input: UserChanges) -> impl Future<Output = laravel::Result<User>> + Send;
}

pub struct MySqlUserRepository;

impl UserRepository for MySqlUserRepository {
    async fn create(&self, input: NewUser) -> laravel::Result<User> {
        create!(User {
            name: input.name.trim().to_owned(),
            email: input.email,
            is_admin: false,
            password: input.password,
        })
        .await
    }

    async fn find_by_email(&self, email: String) -> laravel::Result<Option<User>> {
        User::query().filter(User::email.eq(email)).first().await
    }

    async fn find_by_id(&self, id: u64) -> laravel::Result<Option<User>> {
        User::find(id).await
    }

    async fn update(&self, id: u64, input: UserChanges) -> laravel::Result<User> {
        let mut user = User::find_or_fail(id).await?;
        update!(user { ..input }).await?;
        Ok(user)
    }
}

// src/models/article.rs
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan};

use crate::models::ArticleImage;
use crate::models::User;

#[model]
pub struct Article {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub description: String,
    pub price: Decimal,
    pub image_url: Option<String>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub images: HasMany<ArticleImage>,
}

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        create!(Article {
            user: User::factory(),
            name: fake.sentence(),
            description: fake.paragraph(),
            price: fake.decimal(1..=999, 2),
            image_url: fake.url(),
            published_at: fake.past(30.days()),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}

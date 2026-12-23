// src/models/cart.rs
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Article, User};

#[model]
pub struct Cart {
    pub id: u64,
    pub user_id: u64,
    pub article_id: u64,
    pub quantity: i32,
    pub total_price: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub article: BelongsTo<Article>,
}

#[factory(Cart)]
pub struct CartFactory;

impl CartFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Cart> {
        create!(Cart {
            user: User::factory(),
            article: Article::factory(),
            quantity: 1_i32,
            total_price: fake.decimal(1..=999, 2),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}

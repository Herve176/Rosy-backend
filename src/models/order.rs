// src/models/order.rs
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Cart, Payment, User};

#[model]
pub struct Order {
    pub id: u64,
    pub user_id: u64,
    pub cart_id: u64,
    pub status: String,
    pub payment_method: String,
    pub total_amount: Decimal,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub cart: BelongsTo<Cart>,
    #[has_many]
    pub payments: HasMany<Payment>,
}

#[factory(Order)]
pub struct OrderFactory;

impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            user: User::factory(),
            cart: Cart::factory(),
            status: "pending",
            payment_method: "card",
            total_amount: fake.decimal(1..=999, 2),
            notes: fake.sentence(),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}

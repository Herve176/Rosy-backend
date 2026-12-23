// src/models/payment.rs
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Order;

#[model]
pub struct Payment {
    pub id: u64,
    pub order_id: u64,
    pub payment_method: String,
    pub amount: Decimal,
    pub currency: String,
    pub status: String,
    pub comments: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub order: BelongsTo<Order>,
}

#[factory(Payment)]
pub struct PaymentFactory;

impl PaymentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Payment> {
        create!(Payment {
            order: Order::factory(),
            payment_method: "card",
            amount: fake.decimal(1..=999, 2),
            currency: "EUR",
            status: "completed",
            comments: fake.sentence(),
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}

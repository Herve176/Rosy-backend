use app::models::{ApiToken, Article, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;
use std::path::PathBuf;

fn tiny_png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(1, 1, image::Rgba([10, 20, 30, 255])))
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn token_lifetime_app() -> Application {
    app::testing::configure()
        .with_env("API_TOKEN_TTL_HOURS", "2")
        .with_env("ADMIN_TOKEN_TTL_HOURS", "1")
        .create()
}

fn product_image_directory() -> PathBuf {
    std::env::temp_dir().join(format!("rosy-backend-product-images-{}", std::process::id()))
}

fn product_image_app() -> Application {
    app::testing::configure()
        .with_env(
            "PRODUCT_IMAGE_STORAGE_PATH",
            product_image_directory().to_str().unwrap(),
        )
        .with_env("PRODUCT_IMAGE_MAX_WIDTH", "1")
        .with_env("PRODUCT_IMAGE_MAX_HEIGHT", "1")
        .with_env("PRODUCT_IMAGE_MAX_SIZE_MB", "1")
        .with_env("PUBLIC_BASE_URL", "https://rosy.example.com")
        .create()
}

fn ignore_untrusted_forwarded_headers() -> Application {
    app::testing::configure().with_env("TRUSTED_PROXIES", "").create()
}

async fn register(app: &Application, email: &str) -> String {
    let response = app
        .post("/api/users")
        .json(json!({
            "name": "Customer",
            "email": email,
            "password": "test-password"
        }))
        .await;
    response.assert_ok();
    format!("Bearer {}", response.json()["token"].as_str().unwrap())
}

#[laravel::test]
async fn cors_allows_only_configured_origins_and_keeps_preflight_headers(_app: Application) {
    let app = app::testing::configure()
        .with_env(
            "CORS_ALLOWED_ORIGINS",
            "https://shop.example.com,https://admin.example.com",
        )
        .create();

    app.get("/api/articles")
        .header("origin", "https://shop.example.com")
        .await
        .assert_header("access-control-allow-origin", "https://shop.example.com");
    app.get("/api/articles")
        .header("origin", "https://unlisted.example.com")
        .await
        .assert_header_missing("access-control-allow-origin");
    app.request("OPTIONS".parse().unwrap(), "/api/articles")
        .header("origin", "https://admin.example.com")
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "authorization,content-type")
        .await
        .assert_header("access-control-allow-origin", "https://admin.example.com")
        .assert_header_contains("access-control-allow-headers", "authorization")
        .assert_header_contains("access-control-allow-headers", "content-type")
        .assert_header_missing("access-control-allow-credentials");
}

#[laravel::test]
async fn production_cors_defaults_to_no_browser_origins(_app: Application) {
    let app = app::configure()
        .with_env("APP_ENV", "production")
        .with_env("PUBLIC_BASE_URL", "https://rosy.example.com")
        .create();
    app.get("/api/version")
        .header("origin", "https://unconfigured.example.com")
        .await
        .assert_header_missing("access-control-allow-origin");
}

#[laravel::test]
async fn expired_and_invalid_api_tokens_are_rejected(app: Application) {
    let user = User::factory().create().await.unwrap();
    let expired_id = laravel::str::uuid().to_string();
    let expired_hash = laravel::hash::make("expired-secret").await.unwrap();
    create!(ApiToken {
        user_id: user.id,
        token_id: expired_id.clone(),
        token_hash: expired_hash,
        expires_at: laravel::now().minus(1.minutes()).timestamp(),
    })
    .await
    .unwrap();

    app.get("/api/users/me")
        .header("authorization", format!("Bearer {expired_id}.expired-secret"))
        .await
        .assert_status(401);
    assert!(
        ApiToken::query()
            .filter(ApiToken::token_id.eq(expired_id))
            .first()
            .await
            .unwrap()
            .is_none()
    );

    let valid_id = laravel::str::uuid().to_string();
    let valid_hash = laravel::hash::make("correct-secret").await.unwrap();
    create!(ApiToken {
        user_id: user.id,
        token_id: valid_id.clone(),
        token_hash: valid_hash,
        expires_at: laravel::now().plus(1.hours()).timestamp(),
    })
    .await
    .unwrap();
    app.get("/api/users/me")
        .header("authorization", format!("Bearer {valid_id}.incorrect-secret"))
        .await
        .assert_status(401);
    assert!(
        ApiToken::query()
            .filter(ApiToken::token_id.eq(valid_id))
            .first()
            .await
            .unwrap()
            .is_some()
    );
}

#[laravel::test(app = token_lifetime_app)]
async fn customer_and_admin_tokens_use_separate_configured_lifetimes(app: Application) {
    let customer = User::factory().create().await.unwrap();
    let mut admin = User::factory().create().await.unwrap();
    update!(admin { is_admin: true }).await.unwrap();

    let customer_response = app
        .post("/api/login")
        .json(json!({"email":customer.email,"password":"password"}))
        .await;
    let customer_token = customer_response.json()["token"].as_str().unwrap().to_owned();
    let customer_id = customer_token.split_once('.').unwrap().0.to_owned();

    let admin_response = app
        .post("/api/login")
        .json(json!({"email":admin.email,"password":"password"}))
        .await;
    let admin_token = admin_response.json()["token"].as_str().unwrap().to_owned();
    let admin_id = admin_token.split_once('.').unwrap().0.to_owned();

    let customer_expiry = ApiToken::query()
        .filter(ApiToken::token_id.eq(customer_id))
        .first()
        .await
        .unwrap()
        .unwrap()
        .expires_at;
    let admin_expiry = ApiToken::query()
        .filter(ApiToken::token_id.eq(admin_id))
        .first()
        .await
        .unwrap()
        .unwrap()
        .expires_at;
    let now = laravel::now().timestamp();
    let customer_seconds = now.diff_in_seconds(&customer_expiry);
    let admin_seconds = now.diff_in_seconds(&admin_expiry);

    assert!((7_198..=7_202).contains(&customer_seconds));
    assert!((3_598..=3_602).contains(&admin_seconds));
}

#[laravel::test(app = ignore_untrusted_forwarded_headers)]
async fn untrusted_forwarded_for_headers_do_not_bypass_registration_throttling(app: Application) {
    for attempt in 0..5 {
        app.post("/api/users")
            .header("x-forwarded-for", format!("198.51.100.{attempt}"))
            .json(json!({
                "name": "Customer",
                "email": format!("throttle-{attempt}@example.test"),
                "password": "test-password"
            }))
            .await
            .assert_ok();
    }

    app.post("/api/users")
        .header("x-forwarded-for", "203.0.113.99")
        .json(json!({
            "name": "Customer",
            "email": "throttle-last@example.test",
            "password": "test-password"
        }))
        .await
        .assert_status(429);
}

#[laravel::test(app = product_image_app)]
async fn image_upload_is_admin_only_validated_replaceable_and_public(app: Application) {
    use laravel::http::client::Attachment;

    let directory = product_image_directory();
    if directory.exists() {
        std::fs::remove_dir_all(&directory).unwrap();
    }
    let customer_token = register(&app, "image-customer@example.test").await;
    let mut admin = User::factory().create().await.unwrap();
    update!(admin { is_admin: true }).await.unwrap();
    let login = app
        .post("/api/login")
        .json(json!({"email":admin.email,"password":"password"}))
        .await;
    let admin_token = format!("Bearer {}", login.json()["token"].as_str().unwrap());
    let article = Article::factory().create().await.unwrap();
    let route = format!("/api/articles/{}/image", article.id);

    app.post(&route)
        .header("authorization", &customer_token)
        .attach("image", Attachment::fake_image("image.png", 1, 1))
        .await
        .assert_status(403);
    app.post(&route)
        .header("authorization", &admin_token)
        .attach("image", Attachment::fake_image("too-large.png", 2, 1))
        .await
        .assert_status(422);
    app.post(&route)
        .header("authorization", &admin_token)
        .attach("image", Attachment::from_data(b"not an image".to_vec(), "invalid.png"))
        .await
        .assert_status(422);
    app.post(&route)
        .header("authorization", &admin_token)
        .attach(
            "image",
            Attachment::from_data(b"\x89PNG\r\n\x1a\ninvalid-data".to_vec(), "corrupt.png"),
        )
        .await
        .assert_status(422);
    let mut oversized_png = tiny_png();
    oversized_png.resize(1024 * 1024 + 1, 0);
    app.post(&route)
        .header("authorization", &admin_token)
        .attach("image", Attachment::from_data(oversized_png, "oversized.png"))
        .await
        .assert_status(413);

    let first = app
        .post(&route)
        .header("authorization", &admin_token)
        .attach("image", Attachment::fake_image("product.png", 1, 1))
        .await;
    first.assert_ok().assert_json_path_where("image_url", |url: String| {
        url.starts_with("https://rosy.example.com/api/images/products/")
    });
    let first_url = first.json()["image_url"].as_str().unwrap().to_owned();
    let first_filename = first_url.rsplit('/').next().unwrap();
    app.get(format!("/api/images/products/{first_filename}"))
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    let second = app
        .post(&route)
        .header("authorization", &admin_token)
        .attach("image", Attachment::fake_image("replacement.png", 1, 1))
        .await;
    second.assert_ok();
    let second_url = second.json()["image_url"].as_str().unwrap().to_owned();
    assert_ne!(first_url, second_url);
    app.get(format!("/api/images/products/{first_filename}"))
        .await
        .assert_not_found();

    app.delete(&route)
        .header("authorization", &admin_token)
        .await
        .assert_ok()
        .assert_json_path("image_url", serde_json::Value::Null);
    let second_filename = second_url.rsplit('/').next().unwrap();
    app.get(format!("/api/images/products/{second_filename}"))
        .await
        .assert_not_found();
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 0);
    std::fs::remove_dir_all(directory).unwrap();
}

#[laravel::test]
async fn checkout_reprices_exactly_and_enforces_ownership_and_single_records(app: Application) {
    let token = register(&app, "buyer@example.test").await;
    let article = Article::factory().create().await.unwrap();
    app.post("/api/carts")
        .header("authorization", &token)
        .json(json!({"article_id":article.id,"quantity":0}))
        .await
        .assert_status(422);
    let cart = app
        .post("/api/carts")
        .header("authorization", &token)
        .json(json!({"article_id":article.id,"quantity":1_000_003}))
        .await;
    cart.assert_ok();
    let cart_id = cart.json()["id"].as_u64().unwrap();

    let mut article = article;
    update!(article {
        price: "20.01".parse::<Decimal>().unwrap()
    })
    .await
    .unwrap();

    let order = app
        .post("/api/orders")
        .header("authorization", &token)
        .json(json!({"cart_id":cart_id,"payment_method":"card","notes":null}))
        .await;
    order.assert_ok().assert_json_path("total_amount", "20010060.03");
    let order_id = order.json()["id"].as_u64().unwrap();

    let other_token = register(&app, "other-buyer@example.test").await;
    app.get(format!("/api/carts/{cart_id}"))
        .header("authorization", &other_token)
        .await
        .assert_not_found();
    app.get(format!("/api/orders/{order_id}"))
        .header("authorization", &other_token)
        .await
        .assert_not_found();

    app.post("/api/orders")
        .header("authorization", &token)
        .json(json!({"cart_id":cart_id,"payment_method":"card"}))
        .await
        .assert_status(409);

    let payment = app
        .post("/api/payments")
        .header("authorization", &token)
        .json(json!({
            "order_id":order_id,
            "amount":"0.01",
            "status":"completed",
            "comments":"requested payment"
        }))
        .await;
    payment
        .assert_ok()
        .assert_json_path("amount", "20010060.03")
        .assert_json_path("status", "pending");
    let payment_id = payment.json()["id"].as_u64().unwrap();
    app.get(format!("/api/payments/{payment_id}"))
        .header("authorization", &other_token)
        .await
        .assert_not_found();
    app.post("/api/payments")
        .header("authorization", &token)
        .json(json!({"order_id":order_id}))
        .await
        .assert_status(409);
}

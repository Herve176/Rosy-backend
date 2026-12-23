use app::models::Article;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn protected_endpoints_require_bearer_authentication(app: Application) {
    app.get("/api/carts").await.assert_status(401);
    app.get("/api/orders").await.assert_status(401);
    app.get("/api/payments").await.assert_status(401);
    app.post("/api/logout").await.assert_status(204);
}

#[laravel::test]
async fn the_api_can_patch_and_delete_articles(app: Application) {
    let article = Article::factory().create().await.unwrap();
    let url = format!("/api/articles/{}", article.id);

    app.put(&url)
        .json(json!({
            "user_id": article.user_id,
            "name": " Replaced name ",
            "description": "Replacement description",
            "price": "25.50",
            "image_url": "https://example.com/image.jpg",
        }))
        .await
        .assert_ok()
        .assert_json_path("name", "Replaced name")
        .assert_json_path("description", "Replacement description");

    app.patch(&url)
        .json(json!({ "name": " Updated name ", "image_url": null }))
        .await
        .assert_ok()
        .assert_json_path("name", "Updated name")
        .assert_json_path("description", &article.description)
        .assert_json_path("image_url", serde_json::Value::Null);

    app.delete(&url).await.assert_status(204);
    app.get(&url).await.assert_not_found();
}

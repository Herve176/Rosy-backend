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
async fn anyone_can_browse_but_guests_cannot_change_articles(app: Application) {
    let article = Article::factory().create().await.unwrap();
    let url = format!("/api/articles/{}", article.id);
    app.get("/api/articles")
        .await
        .assert_ok()
        .assert_json_path("0.id", article.id);
    app.get(&url).await.assert_ok();
    app.post("/api/articles").await.assert_status(401);
    app.put(&url).await.assert_status(401);
    app.patch(&url).await.assert_status(401);
    app.delete(&url).await.assert_status(401);
}

#[laravel::test]
async fn customers_cannot_promote_themselves_or_write_articles(app: Application) {
    let response = app
        .post("/api/users")
        .json(json!({
            "name":"Client", "email":"client@example.com", "password":"test-password", "is_admin":true
        }))
        .await;
    response.assert_ok().assert_json_path("user.is_admin", false);
    let auth = format!("Bearer {}", response.json()["token"].as_str().unwrap());
    app.patch("/api/users/me")
        .header("authorization", &auth)
        .json(json!({"is_admin":true,"name":"Customer"}))
        .await
        .assert_ok()
        .assert_json_path("is_admin", false);
    app.post("/api/articles")
        .header("authorization", &auth)
        .await
        .assert_status(403);
    app.patch("/api/articles/1")
        .header("authorization", &auth)
        .await
        .assert_status(403);
    app.put("/api/articles/1")
        .header("authorization", &auth)
        .await
        .assert_status(403);
    app.delete("/api/articles/1")
        .header("authorization", &auth)
        .await
        .assert_status(403);
}

#[laravel::test]
async fn administrators_can_manage_articles_without_transferring_ownership(app: Application) {
    use app::models::User;
    use laravel::model::update;
    let mut admin = User::factory().create().await.unwrap();
    update!(admin { is_admin: true }).await.unwrap();
    let response = app
        .post("/api/login")
        .json(json!({"email":admin.email,"password":"password"}))
        .await;
    response.assert_ok().assert_json_path("user.is_admin", true);
    let auth = format!("Bearer {}", response.json()["token"].as_str().unwrap());
    let payload =
        json!({"name":" Huile ","description":"Flacon","price":"25.50","image_url":null,"user_id":admin.id+100});
    let created = app
        .post("/api/articles")
        .header("authorization", &auth)
        .json(payload.clone())
        .await;
    created
        .assert_ok()
        .assert_json_path("name", "Huile")
        .assert_json_path("user_id", admin.id);
    let url = format!("/api/articles/{}", created.json()["id"]);
    app.put(&url)
        .header("authorization", &auth)
        .json(payload)
        .await
        .assert_ok()
        .assert_json_path("user_id", admin.id);
    app.patch(&url)
        .header("authorization", &auth)
        .json(json!({"name":" Updated name ","image_url":null,"user_id":999}))
        .await
        .assert_ok()
        .assert_json_path("name", "Updated name")
        .assert_json_path("description", "Flacon")
        .assert_json_path("user_id", admin.id);
    app.delete(&url).header("authorization", &auth).await.assert_status(204);
    app.get(&url).await.assert_not_found();
    app.post("/api/logout")
        .header("authorization", &auth)
        .await
        .assert_status(204);
    app.get("/api/users/me")
        .header("authorization", &auth)
        .await
        .assert_status(401);
}

#[laravel::test]
async fn dashboard_preflight_allows_bearer_requests(app: Application) {
    app.request("OPTIONS".parse().unwrap(), "/api/articles")
        .header("origin", "http://localhost:4201")
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "authorization,content-type")
        .await
        .assert_header_contains("access-control-allow-headers", "authorization")
        .assert_header_contains("access-control-allow-headers", "content-type");
}

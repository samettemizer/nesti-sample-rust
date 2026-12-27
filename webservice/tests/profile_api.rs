use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_user_can_change_their_name(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.patch("/api/profile")
        .json(json!({ "name": "Grace" }))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("id", user.id)
        .assert_json_path("name", "Grace")
        .assert_json_path("email", &user.email)
        .assert_json_missing_path("password");
    app.assert_database_has("users", json!({ "id": user.id, "name": "Grace" }))
        .await;
}

#[laravel::test]
async fn other_users_keep_their_name(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let other = create!(User::factory() { name: "Linus" }).await.unwrap();

    app.patch("/api/profile")
        .json(json!({ "name": "Grace" }))
        .acting_as(&user)
        .await
        .assert_ok();
    app.assert_database_has("users", json!({ "id": other.id, "name": "Linus" }))
        .await;
}

#[laravel::test]
async fn only_the_name_can_be_changed(app: Application) {
    let user = create!(User::factory() { name: "Ada", email: "ada@example.com" })
        .await
        .unwrap();

    app.patch("/api/profile")
        .json(json!({ "name": "Grace", "email": "grace@example.com" }))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("email", "ada@example.com");
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "name": "Grace", "email": "ada@example.com" }),
    )
    .await;
}

#[laravel::test]
async fn a_name_is_required(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    for body in [json!({}), json!({ "name": "" })] {
        app.patch("/api/profile")
            .json(body)
            .acting_as(&user)
            .await
            .assert_unprocessable()
            .assert_invalid(&["name"]);
    }
    app.assert_database_has("users", json!({ "id": user.id, "name": "Ada" }))
        .await;
}

#[laravel::test]
async fn a_name_may_have_eighty_characters(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    for name in ["a".repeat(80), "é".repeat(80)] {
        app.patch("/api/profile")
            .json(json!({ "name": name }))
            .acting_as(&user)
            .await
            .assert_ok();
        app.assert_database_has("users", json!({ "id": user.id, "name": name }))
            .await;
    }
}

#[laravel::test]
async fn a_name_over_eighty_characters_is_rejected(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.patch("/api/profile")
        .json(json!({ "name": "a".repeat(81) }))
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);
    app.assert_database_has("users", json!({ "id": user.id, "name": "Ada" }))
        .await;
}

#[laravel::test]
async fn guests_cannot_change_a_name(app: Application) {
    app.patch("/api/profile")
        .json(json!({ "name": "Grace" }))
        .await
        .assert_unauthorized();
}

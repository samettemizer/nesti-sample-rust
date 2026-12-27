use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_use_the_todo_routes(app: Application) {
    let todo = create!(Todo::factory() { title: "Private" }).await.unwrap();

    app.get("/api/todos").await.assert_unauthorized();
    app.post("/api/todos")
        .json(json!({ "title": "Buy milk" }))
        .await
        .assert_unauthorized();
    app.patch(format!("/api/todos/{}", todo.id))
        .json(json!({ "done": true }))
        .await
        .assert_unauthorized();

    app.assert_database_count("todos", 1).await;
    app.assert_database_has("todos", json!({ "id": todo.id, "done": false }))
        .await;
}

#[laravel::test]
async fn the_list_holds_only_the_users_own_todos_oldest_first(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();
    let first = create!(Todo::factory() { title: "First", user: &user }).await.unwrap();
    create!(Todo::factory() { title: "Someone else's" }).await.unwrap();
    create!(Todo::factory() { title: "Second", done: true, user: &user })
        .await
        .unwrap();

    app.get("/api/todos")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.id", first.id)
        .assert_json_path("data.0.title", "First")
        .assert_json_path("data.0.done", false)
        .assert_json_path_where("data.0.created_at", |at: String| !at.is_empty())
        .assert_json_missing_path("data.0.user_id")
        .assert_json_path("data.1.title", "Second")
        .assert_json_path("data.1.done", true);
}

#[laravel::test]
async fn creating_a_todo_ignores_a_supplied_owner_and_done_flag(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();
    let other = create!(User::factory() { email: "bob@example.com" }).await.unwrap();

    app.post("/api/todos")
        .json(json!({ "title": "Buy milk", "user_id": other.id, "done": true }))
        .acting_as(&user)
        .await
        .assert_created()
        .assert_json_path("data.title", "Buy milk")
        .assert_json_path("data.done", false)
        .assert_json_missing_path("data.user_id");

    app.assert_database_count("todos", 1).await;
    app.assert_database_has(
        "todos",
        json!({ "title": "Buy milk", "user_id": user.id, "done": false }),
    )
    .await;
}

#[laravel::test]
async fn an_invalid_title_is_rejected(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();

    for body in [json!({}), json!({ "title": "" }), json!({ "title": "a".repeat(121) })] {
        app.post("/api/todos")
            .json(body)
            .acting_as(&user)
            .await
            .assert_unprocessable()
            .assert_invalid(&["title"]);
    }

    app.assert_database_empty("todos").await;
}

#[laravel::test]
async fn a_title_of_120_characters_is_accepted(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();

    app.post("/api/todos")
        .json(json!({ "title": "a".repeat(120) }))
        .acting_as(&user)
        .await
        .assert_created();

    app.assert_database_has("todos", json!({ "title": "a".repeat(120) }))
        .await;
}

#[laravel::test]
async fn the_owner_can_set_and_clear_the_done_flag(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();
    let todo = create!(Todo::factory() { title: "Buy milk", user: &user })
        .await
        .unwrap();

    for flag in [true, false] {
        app.patch(format!("/api/todos/{}", todo.id))
            .json(json!({ "done": flag, "title": "Changed" }))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_json_path("data.id", todo.id)
            .assert_json_path("data.title", "Buy milk")
            .assert_json_path("data.done", flag);

        app.assert_database_has("todos", json!({ "id": todo.id, "title": "Buy milk", "done": flag }))
            .await;
    }
}

#[laravel::test]
async fn another_users_todo_cannot_be_changed(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();
    let todo = create!(Todo::factory() { title: "Private" }).await.unwrap();

    app.patch(format!("/api/todos/{}", todo.id))
        .json(json!({ "done": true }))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_database_has("todos", json!({ "id": todo.id, "done": false }))
        .await;
}

#[laravel::test]
async fn an_unknown_todo_is_not_found(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();
    let todo = create!(Todo::factory() { title: "Only one", user: &user })
        .await
        .unwrap();

    app.patch(format!("/api/todos/{}", todo.id + 1))
        .json(json!({ "done": true }))
        .acting_as(&user)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn updating_needs_the_done_flag(app: Application) {
    let user = create!(User::factory() { email: "ada@example.com" }).await.unwrap();
    let todo = create!(Todo::factory() { title: "Buy milk", user: &user })
        .await
        .unwrap();

    app.patch(format!("/api/todos/{}", todo.id))
        .json(json!({}))
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["done"]);
}

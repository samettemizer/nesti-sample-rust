use app::models::User;
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_database_seeder_creates_the_demo_accounts_once(app: Application) {
    app.seed(seeders::database).await;
    app.seed(seeders::database).await;

    app.assert_database_has("users", json!({ "email": "admin@example.com", "name": "Admin" }))
        .await;
    app.assert_database_has("users", json!({ "email": "user24@example.com" }))
        .await;
    app.assert_database_count("users", 25).await;
}

#[laravel::test]
async fn the_database_seeder_creates_the_admins_todos_once(app: Application) {
    app.seed(seeders::database).await;
    app.seed(seeders::database).await;

    let admin = User::all()
        .await
        .unwrap()
        .into_iter()
        .find(|user| user.email == "admin@example.com")
        .unwrap();

    app.assert_database_has("todos", json!({ "user_id": admin.id, "done": true }))
        .await;
    app.assert_database_has("todos", json!({ "user_id": admin.id, "done": false }))
        .await;
    app.assert_database_count("todos", 4).await;
}

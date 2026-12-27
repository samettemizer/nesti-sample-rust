use app::models::{Bookmark, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn listing_returns_only_the_signed_in_users_bookmarks(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let other = create!(User::factory() { name: "Grace" }).await.unwrap();
    let own = create!(Bookmark::factory() {
        user_id: user.id,
        title: "Mine",
        url: "https://example.com/mine",
    })
    .await
    .unwrap();
    create!(Bookmark::factory() { user_id: other.id, title: "Theirs" })
        .await
        .unwrap();

    app.get("/api/bookmarks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", own.id)
        .assert_json_path("data.0.title", "Mine")
        .assert_json_path("data.0.url", "https://example.com/mine")
        .assert_json_path_where("data.0.created_at", |at: String| !at.is_empty())
        .assert_json_missing_path("data.0.user_id");
}

#[laravel::test]
async fn listing_is_newest_first(app: Application) {
    // Creating the user between the two readings keeps them apart.
    let older = laravel::now().timestamp();
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let newer = laravel::now().timestamp();

    // The newer bookmark gets the lower id, so ordering by id alone would fail.
    create!(Bookmark::factory() { user_id: user.id, title: "Newer", created_at: newer })
        .await
        .unwrap();
    create!(Bookmark::factory() { user_id: user.id, title: "Older", created_at: older })
        .await
        .unwrap();

    app.get("/api/bookmarks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.title", "Newer")
        .assert_json_path("data.1.title", "Older");
}

#[laravel::test]
async fn bookmarks_created_at_the_same_time_list_the_higher_id_first(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let at = laravel::now().timestamp();
    let first = create!(Bookmark::factory() { user_id: user.id, created_at: at })
        .await
        .unwrap();
    let second = create!(Bookmark::factory() { user_id: user.id, created_at: at })
        .await
        .unwrap();

    app.get("/api/bookmarks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", second.id)
        .assert_json_path("data.1.id", first.id);
}

#[laravel::test]
async fn creating_stores_a_bookmark_for_the_signed_in_user(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.post("/api/bookmarks")
        .json(json!({ "title": "Rust", "url": "https://www.rust-lang.org/learn" }))
        .acting_as(&user)
        .await
        .assert_created()
        .assert_json_path("data.title", "Rust")
        .assert_json_path("data.url", "https://www.rust-lang.org/learn")
        .assert_json_path_where("data.id", |id: u64| id > 0)
        .assert_json_path_where("data.created_at", |at: String| !at.is_empty())
        .assert_json_missing_path("data.user_id");

    app.assert_database_count("bookmarks", 1).await;
    app.assert_database_has(
        "bookmarks",
        json!({
            "user_id": user.id,
            "title": "Rust",
            "url": "https://www.rust-lang.org/learn",
        }),
    )
    .await;
}

#[laravel::test]
async fn a_user_id_in_the_body_never_assigns_the_bookmark_to_that_user(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let other = create!(User::factory() { name: "Grace" }).await.unwrap();

    app.post("/api/bookmarks")
        .json(json!({
            "title": "Rust",
            "url": "https://www.rust-lang.org",
            "user_id": other.id,
        }))
        .acting_as(&user)
        .await;

    app.assert_database_missing("bookmarks", json!({ "user_id": other.id }))
        .await;
}

#[laravel::test]
async fn creating_needs_a_title_and_a_url(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.post("/api/bookmarks")
        .json(json!({}))
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["title", "url"]);

    app.assert_database_empty("bookmarks").await;
}

#[laravel::test]
async fn a_title_of_100_characters_is_accepted(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let title = "a".repeat(100);

    app.post("/api/bookmarks")
        .json(json!({ "title": title, "url": "https://example.com" }))
        .acting_as(&user)
        .await
        .assert_created();

    app.assert_database_has("bookmarks", json!({ "title": title })).await;
}

#[laravel::test]
async fn a_title_of_101_characters_is_rejected(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.post("/api/bookmarks")
        .json(json!({ "title": "a".repeat(101), "url": "https://example.com" }))
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    app.assert_database_empty("bookmarks").await;
}

#[laravel::test]
async fn a_malformed_url_is_rejected(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.post("/api/bookmarks")
        .json(json!({ "title": "Rust", "url": "not a url" }))
        .acting_as(&user)
        .await
        .assert_unprocessable()
        .assert_invalid(&["url"]);

    app.assert_database_empty("bookmarks").await;
}

#[laravel::test]
async fn owners_can_delete_their_bookmark(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let bookmark = create!(Bookmark::factory() { user_id: user.id }).await.unwrap();

    app.delete(format!("/api/bookmarks/{}", bookmark.id))
        .acting_as(&user)
        .await
        .assert_no_content();

    app.assert_database_missing("bookmarks", json!({ "id": bookmark.id }))
        .await;
}

#[laravel::test]
async fn deleting_another_users_bookmark_is_forbidden_and_keeps_it(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let other = create!(User::factory() { name: "Grace" }).await.unwrap();
    let bookmark = create!(Bookmark::factory() { user_id: other.id }).await.unwrap();

    app.delete(format!("/api/bookmarks/{}", bookmark.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_database_has("bookmarks", json!({ "id": bookmark.id, "user_id": other.id }))
        .await;
}

#[laravel::test]
async fn deleting_an_unknown_bookmark_is_not_found(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let bookmark = create!(Bookmark::factory() { user_id: user.id }).await.unwrap();

    app.delete(format!("/api/bookmarks/{}", bookmark.id + 1))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_database_count("bookmarks", 1).await;
}

#[laravel::test]
async fn guests_cannot_use_bookmarks(app: Application) {
    let owner = create!(User::factory() { name: "Ada" }).await.unwrap();
    let bookmark = create!(Bookmark::factory() { user_id: owner.id, title: "Kept" })
        .await
        .unwrap();

    app.get("/api/bookmarks").await.assert_unauthorized();
    app.post("/api/bookmarks")
        .json(json!({ "title": "Rust", "url": "https://www.rust-lang.org" }))
        .await
        .assert_unauthorized();
    app.delete(format!("/api/bookmarks/{}", bookmark.id))
        .await
        .assert_unauthorized();

    app.assert_database_count("bookmarks", 1).await;
    app.assert_database_has("bookmarks", json!({ "id": bookmark.id, "title": "Kept" }))
        .await;
}

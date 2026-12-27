use std::time::Duration;

use app::models::{Announcement, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_read_or_publish_announcements(app: Application) {
    app.get("/api/announcements").await.assert_unauthorized();
    app.post("/api/announcements")
        .json(json!({ "title": "Hello", "message": "World" }))
        .await
        .assert_unauthorized();

    app.assert_database_empty("announcements").await;
}

#[laravel::test]
async fn announcements_are_listed_newest_first(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let now = laravel::now();
    let newest = create!(Announcement::factory() {
        title: "Newest",
        message: "Newest message",
        created_at: now.clone(),
    })
    .await
    .unwrap();
    create!(Announcement::factory() {
        title: "Oldest",
        created_at: now.clone() - Duration::from_secs(7200),
    })
    .await
    .unwrap();
    create!(Announcement::factory() {
        title: "Middle",
        created_at: now - Duration::from_secs(3600),
    })
    .await
    .unwrap();

    app.get("/api/announcements")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", newest.id)
        .assert_json_path("data.0.title", "Newest")
        .assert_json_path("data.0.message", "Newest message")
        .assert_json_path_where("data.0.created_at", |value: String| !value.is_empty())
        .assert_json_missing_path("data.0.updated_at")
        .assert_json_path("data.1.title", "Middle")
        .assert_json_path("data.2.title", "Oldest")
        .assert_json_missing_path("data.3");
}

#[laravel::test]
async fn announcements_with_equal_timestamps_are_listed_by_descending_id(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();
    let now = laravel::now();
    let first = create!(Announcement::factory() { created_at: now.clone() })
        .await
        .unwrap();
    let second = create!(Announcement::factory() { created_at: now }).await.unwrap();

    app.get("/api/announcements")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", second.id)
        .assert_json_path("data.1.id", first.id);
}

#[laravel::test]
async fn a_signed_in_user_can_publish_an_announcement(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    app.post("/api/announcements")
        .json(json!({ "title": "Office closed", "message": "We are back on Monday." }))
        .acting_as(&user)
        .await
        .assert_created()
        .assert_json_path_where("data.id", |id: u64| id > 0)
        .assert_json_path("data.title", "Office closed")
        .assert_json_path("data.message", "We are back on Monday.")
        .assert_json_path_where("data.created_at", |value: String| !value.is_empty());

    app.assert_database_count("announcements", 1).await;
    app.assert_database_has(
        "announcements",
        json!({ "title": "Office closed", "message": "We are back on Monday." }),
    )
    .await;
}

#[laravel::test]
async fn a_title_and_a_message_are_required(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    for body in [json!({}), json!({ "title": "", "message": "" })] {
        app.post("/api/announcements")
            .json(body)
            .acting_as(&user)
            .await
            .assert_unprocessable()
            .assert_invalid(&["title", "message"]);
    }

    app.assert_database_empty("announcements").await;
}

#[laravel::test]
async fn a_title_has_at_most_150_characters(app: Application) {
    let user = create!(User::factory() { name: "Ada" }).await.unwrap();

    for character in ["a", "é"] {
        app.post("/api/announcements")
            .json(json!({ "title": character.repeat(150), "message": "Fits" }))
            .acting_as(&user)
            .await
            .assert_created();
        app.post("/api/announcements")
            .json(json!({ "title": character.repeat(151), "message": "Too long" }))
            .acting_as(&user)
            .await
            .assert_unprocessable()
            .assert_invalid(&["title"]);
    }

    app.assert_database_count("announcements", 2).await;
}

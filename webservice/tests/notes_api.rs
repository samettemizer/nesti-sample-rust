use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use app::models::{Note, User};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

/// Assert that the response reports a validation error on `title` and none on `body`.
fn assert_only_title_is_invalid(response: &TestResponse) {
    response.assert_status(422).assert_json_missing_path("errors.body");

    // The missing-path assertion panics exactly when the title has an error.
    let title_is_missing = catch_unwind(AssertUnwindSafe(|| {
        response.assert_json_missing_path("errors.title");
    }));
    assert!(title_is_missing.is_err(), "expected a validation error on `title`");
}

#[laravel::test]
async fn guests_cannot_list_notes(app: Application) {
    app.get("/api/notes").json(json!({})).await.assert_unauthorized();
}

#[laravel::test]
async fn guests_cannot_create_notes(app: Application) {
    app.post("/api/notes")
        .json(json!({ "title": "Groceries" }))
        .await
        .assert_unauthorized();

    let user = User::factory().create().await.unwrap();

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 0);
}

#[laravel::test]
async fn notes_are_listed_newest_first(app: Application) {
    let user = User::factory().create().await.unwrap();
    let newest = Note::factory()
        .written_at(laravel::now().into())
        .create()
        .await
        .unwrap();
    let oldest = Note::factory()
        .written_at((laravel::now() - Duration::from_secs(7200)).into())
        .create()
        .await
        .unwrap();
    let middle = Note::factory()
        .written_at((laravel::now() - Duration::from_secs(3600)).into())
        .create()
        .await
        .unwrap();

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", newest.id)
        .assert_json_path("data.1.id", middle.id)
        .assert_json_path("data.2.id", oldest.id);
}

#[laravel::test]
async fn notes_with_equal_timestamps_are_listed_by_highest_id(app: Application) {
    let user = User::factory().create().await.unwrap();
    let now: Timestamp = laravel::now().into();
    let first = Note::factory().written_at(now).create().await.unwrap();
    let second = Note::factory().written_at(now).create().await.unwrap();

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", second.id)
        .assert_json_path("data.1.id", first.id);
}

#[laravel::test]
async fn notes_are_paginated_by_ten(app: Application) {
    let user = User::factory().create().await.unwrap();
    let now: Timestamp = laravel::now().into();
    let mut ids = Vec::new();
    for _ in 0..11 {
        let note = Note::factory().written_at(now).create().await.unwrap();
        ids.push(note.id);
    }

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", ids[10])
        .assert_json_path("data.9.id", ids[1])
        .assert_json_missing_path("data.10")
        .assert_json_path("links.prev", json!(null))
        .assert_json_path("links.next", "http://localhost/api/notes?page=2")
        .assert_json_path("meta.current_page", 1)
        .assert_json_path("meta.last_page", 2)
        .assert_json_path("meta.per_page", 10)
        .assert_json_path("meta.total", 11);

    app.get("/api/notes?page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", ids[0])
        .assert_json_missing_path("data.1")
        .assert_json_path("links.prev", "http://localhost/api/notes?page=1")
        .assert_json_path("links.next", json!(null))
        .assert_json_path("meta.current_page", 2);
}

#[laravel::test]
async fn users_can_create_a_note(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/api/notes")
        .json(json!({ "title": "Groceries", "body": "Milk and eggs" }))
        .acting_as(&user)
        .await
        .assert_status(201)
        .assert_json_path("data.title", "Groceries")
        .assert_json_path("data.body", "Milk and eggs");

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1)
        .assert_json_path("data.0.title", "Groceries")
        .assert_json_path("data.0.body", "Milk and eggs");
}

#[laravel::test]
async fn the_body_is_optional(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/api/notes")
        .json(json!({ "title": "Groceries" }))
        .acting_as(&user)
        .await
        .assert_status(201)
        .assert_json_path("data.title", "Groceries")
        .assert_json_path("data.body", json!(null));
}

#[laravel::test]
async fn the_title_is_required(app: Application) {
    let user = User::factory().create().await.unwrap();

    for input in [
        json!({ "body": "Milk and eggs" }),
        json!({ "title": "", "body": "Milk and eggs" }),
    ] {
        let response = app.post("/api/notes").json(input).acting_as(&user).await;

        assert_only_title_is_invalid(&response);
    }

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 0);
}

#[laravel::test]
async fn the_title_may_have_at_most_120_characters(app: Application) {
    let user = User::factory().create().await.unwrap();
    let longest = "a".repeat(120);
    let too_long = "a".repeat(121);

    app.post("/api/notes")
        .json(json!({ "title": longest }))
        .acting_as(&user)
        .await
        .assert_status(201)
        .assert_json_path("data.title", &longest);

    let response = app
        .post("/api/notes")
        .json(json!({ "title": too_long }))
        .acting_as(&user)
        .await;

    assert_only_title_is_invalid(&response);

    app.get("/api/notes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("meta.total", 1);
}

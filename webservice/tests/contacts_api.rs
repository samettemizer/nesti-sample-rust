use app::models::{Contact, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_list_contacts(app: Application) {
    app.get("/api/contacts").json(json!({})).await.assert_unauthorized();
}

#[laravel::test]
async fn guests_cannot_create_contacts(app: Application) {
    app.post("/api/contacts")
        .json(json!({ "name": "Ada", "email": "ada@example.com" }))
        .await
        .assert_unauthorized();

    app.assert_database_empty("contacts").await;
}

#[laravel::test]
async fn guests_cannot_update_contacts(app: Application) {
    let contact = create!(Contact::factory() { name: "Ada", email: "ada@example.com" })
        .await
        .unwrap();

    app.put(format!("/api/contacts/{}", contact.id))
        .json(json!({ "name": "Grace", "email": "grace@example.com" }))
        .await
        .assert_unauthorized();

    app.assert_database_has(
        "contacts",
        json!({ "id": contact.id, "name": "Ada", "email": "ada@example.com" }),
    )
    .await;
}

#[laravel::test]
async fn the_list_holds_only_own_contacts_sorted_by_name(app: Application) {
    let user = User::factory().create().await.unwrap();
    create!(Contact::factory() { name: "Linus", user: &user })
        .await
        .unwrap();
    create!(Contact::factory() { name: "Ada", user: &user }).await.unwrap();
    create!(Contact::factory() { name: "Grace", user: &user })
        .await
        .unwrap();
    create!(Contact::factory() { name: "Barbara" }).await.unwrap();

    app.get("/api/contacts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 3)
        .assert_json_path("data.0.name", "Ada")
        .assert_json_path("data.1.name", "Grace")
        .assert_json_path("data.2.name", "Linus")
        .assert_json_path_where("data.0.email", |email: String| !email.is_empty())
        .assert_json_path_where("data.0.created_at", |at: String| !at.is_empty())
        .assert_json_missing_path("data.0.user_id");
}

#[laravel::test]
async fn the_list_is_empty_when_only_others_have_contacts(app: Application) {
    let user = User::factory().create().await.unwrap();
    Contact::factory().count(2).create().await.unwrap();

    app.get("/api/contacts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0);
}

#[laravel::test]
async fn creating_stores_the_contact_for_the_signed_in_user(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/api/contacts")
        .acting_as(&user)
        .json(json!({ "name": "Ada", "email": "ada@example.com" }))
        .await
        .assert_created()
        .assert_json_path("data.name", "Ada")
        .assert_json_path("data.email", "ada@example.com")
        .assert_json_path_where("data.id", |id: u64| id > 0)
        .assert_json_path_where("data.created_at", |at: String| !at.is_empty())
        .assert_json_missing_path("data.user_id");

    app.assert_database_count("contacts", 1).await;
    app.assert_database_has(
        "contacts",
        json!({ "user_id": user.id, "name": "Ada", "email": "ada@example.com" }),
    )
    .await;
}

#[laravel::test]
async fn a_submitted_owner_never_receives_the_contact(app: Application) {
    let user = User::factory().create().await.unwrap();
    let other = User::factory().create().await.unwrap();

    let _response = app
        .post("/api/contacts")
        .acting_as(&user)
        .json(json!({ "name": "Ada", "email": "ada@example.com", "user_id": other.id }))
        .await;

    app.assert_database_missing("contacts", json!({ "user_id": other.id }))
        .await;
}

#[laravel::test]
async fn creating_needs_a_name_and_an_email(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/api/contacts")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "email"]);

    app.assert_database_empty("contacts").await;
}

#[laravel::test]
async fn a_name_may_have_at_most_80_characters(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/api/contacts")
        .acting_as(&user)
        .json(json!({ "name": "a".repeat(80), "email": "ada@example.com" }))
        .await
        .assert_created();

    app.post("/api/contacts")
        .acting_as(&user)
        .json(json!({ "name": "a".repeat(81), "email": "ada@example.com" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    app.assert_database_count("contacts", 1).await;
}

#[laravel::test]
async fn a_malformed_email_is_rejected(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.post("/api/contacts")
        .acting_as(&user)
        .json(json!({ "name": "Ada", "email": "not-an-email" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.assert_database_empty("contacts").await;
}

#[laravel::test]
async fn an_own_contact_can_be_updated(app: Application) {
    let user = User::factory().create().await.unwrap();
    let contact = create!(Contact::factory() { name: "Ada", user: &user }).await.unwrap();

    app.put(format!("/api/contacts/{}", contact.id))
        .acting_as(&user)
        .json(json!({ "name": "Grace", "email": "grace@example.com" }))
        .await
        .assert_ok()
        .assert_json_path("data.id", contact.id)
        .assert_json_path("data.name", "Grace")
        .assert_json_path("data.email", "grace@example.com")
        .assert_json_path_where("data.created_at", |at: String| !at.is_empty())
        .assert_json_missing_path("data.user_id");

    app.assert_database_has(
        "contacts",
        json!({
            "id": contact.id,
            "user_id": user.id,
            "name": "Grace",
            "email": "grace@example.com",
        }),
    )
    .await;
}

#[laravel::test]
async fn an_invalid_update_changes_nothing(app: Application) {
    let user = User::factory().create().await.unwrap();
    let contact = create!(Contact::factory() {
        name: "Ada",
        email: "ada@example.com",
        user: &user,
    })
    .await
    .unwrap();

    app.put(format!("/api/contacts/{}", contact.id))
        .acting_as(&user)
        .json(json!({ "name": "a".repeat(81), "email": "not-an-email" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "email"]);

    app.assert_database_has(
        "contacts",
        json!({ "id": contact.id, "name": "Ada", "email": "ada@example.com" }),
    )
    .await;
}

#[laravel::test]
async fn a_contact_of_another_user_cannot_be_updated(app: Application) {
    let user = User::factory().create().await.unwrap();
    let owner = User::factory().create().await.unwrap();
    let contact = create!(Contact::factory() {
        name: "Ada",
        email: "ada@example.com",
        user: &owner,
    })
    .await
    .unwrap();

    app.put(format!("/api/contacts/{}", contact.id))
        .acting_as(&user)
        .json(json!({ "name": "Grace", "email": "grace@example.com" }))
        .await
        .assert_forbidden();

    app.assert_database_has(
        "contacts",
        json!({
            "id": contact.id,
            "user_id": owner.id,
            "name": "Ada",
            "email": "ada@example.com",
        }),
    )
    .await;
}

#[laravel::test]
async fn updating_an_unknown_contact_returns_not_found(app: Application) {
    let user = User::factory().create().await.unwrap();
    let contact = create!(Contact::factory() { user: &user }).await.unwrap();

    app.put(format!("/api/contacts/{}", contact.id + 1))
        .acting_as(&user)
        .json(json!({ "name": "Grace", "email": "grace@example.com" }))
        .await
        .assert_not_found();
}

use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Todo, User};

/// Give the demo admin a few to-dos, once.
#[seeder]
pub async fn todos() -> laravel::Result<()> {
    let admin = User::query()
        .filter(User::email.eq("admin@example.com"))
        .order_by(User::id)
        .first()
        .await?
        .or_abort(404)?;

    let existing = Todo::query()
        .filter(Todo::user_id.eq(admin.id))
        .order_by(Todo::id)
        .first()
        .await?;
    if existing.is_some() {
        return Ok(());
    }

    for (text, is_done) in [
        ("Read the welcome guide", true),
        ("Set up the project", true),
        ("Invite the team", false),
        ("Plan the first release", false),
    ] {
        create!(Todo::factory() { title: text, done: is_done, user: &admin }).await?;
    }

    Ok(())
}

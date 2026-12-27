use laravel::db::seeder;
use laravel::model::create;

use crate::models::Announcement;

#[seeder]
pub async fn announcements() -> laravel::Result<()> {
    if Announcement::query().count().await? > 0 {
        return Ok(());
    }

    for (heading, body) in [
        (
            "Welcome to the admin panel",
            "This is where news for everyone is published.",
        ),
        (
            "Planned maintenance",
            "The panel is briefly unavailable on Sunday morning.",
        ),
        (
            "Announcements are here",
            "Every signed-in user can now publish an announcement.",
        ),
    ] {
        create!(Announcement::factory() { title: heading, message: body }).await?;
    }

    Ok(())
}

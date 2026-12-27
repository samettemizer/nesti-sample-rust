use laravel::db::seeder;

mod announcements;
mod users;

pub use announcements::announcements;
pub use users::users;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    announcements().await?;

    Ok(())
}

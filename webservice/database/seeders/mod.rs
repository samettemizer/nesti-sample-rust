use laravel::db::seeder;

mod todos;
mod users;

pub use todos::todos;
pub use users::users;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    todos().await?;

    Ok(())
}

use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Announcement {
    pub id: u64,
    pub title: String,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Announcement)]
pub struct AnnouncementFactory;

impl AnnouncementFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Announcement> {
        create!(Announcement {
            title: format!("Welcome {}", fake.name()),
            message: format!("Please say hello to {}.", fake.name()),
        })
    }
}

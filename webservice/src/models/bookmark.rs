use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Bookmark {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub url: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Bookmark)]
pub struct BookmarkFactory;

impl BookmarkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Bookmark> {
        create!(Bookmark {
            // Matches no user: callers set the owner, or the foreign key rejects the row.
            user_id: 0_u64,
            title: fake.name(),
            url: "https://example.com/article",
        })
    }
}

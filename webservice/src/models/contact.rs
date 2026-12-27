use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Contact {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub email: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct ContactPolicy;

impl ContactPolicy {
    /// Only the owner may change a contact.
    pub fn update(user: &User, contact: &Contact) -> bool {
        contact.user_id == user.id
    }
}

#[factory(Contact)]
pub struct ContactFactory;

impl ContactFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Contact> {
        create!(Contact {
            user: User::factory(),
            name: fake.name(),
            email: fake.unique().email(),
        })
    }
}

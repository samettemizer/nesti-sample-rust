use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Todo {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    #[default]
    pub done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TodoPolicy;

impl TodoPolicy {
    /// Only the owner may change a to-do.
    pub fn update(user: &User, todo: &Todo) -> bool {
        todo.user_id == user.id
    }
}

#[factory(Todo)]
pub struct TodoFactory;

impl TodoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Todo> {
        create!(Todo {
            user: User::factory(),
            title: fake.sentence(),
        })
    }

    pub fn completed(self) -> Self {
        self.state(|todo, _| todo.done(true))
    }
}

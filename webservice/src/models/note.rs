use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Note)]
pub struct NoteFactory;

impl NoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Note> {
        create!(Note {
            title: fake.name(),
            body: fake.name(),
        })
    }

    pub fn written_at(self, at: Timestamp) -> Self {
        self.state(move |note, _| note.created_at(at))
    }
}

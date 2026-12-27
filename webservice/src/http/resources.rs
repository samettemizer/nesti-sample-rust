use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Note, User};

/// The user fields the API exposes.
#[derive(Serialize)]
pub struct UserResource {
    id: u64,
    name: String,
    email: String,
    created_at: Timestamp,
}

impl From<User> for UserResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            created_at: user.created_at,
        }
    }
}

/// The note fields the API exposes.
#[derive(Serialize)]
pub struct NoteResource {
    id: u64,
    title: String,
    body: Option<String>,
    created_at: Timestamp,
}

impl From<Note> for NoteResource {
    fn from(note: Note) -> Self {
        Self {
            id: note.id,
            title: note.title,
            body: note.body,
            created_at: note.created_at,
        }
    }
}

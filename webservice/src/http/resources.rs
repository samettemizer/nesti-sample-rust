use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Todo, User};

/// Wraps a response body in a `data` key.
#[derive(Serialize)]
pub struct Data<T> {
    pub data: T,
}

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

/// The to-do fields the API exposes.
#[derive(Serialize)]
pub struct TodoResource {
    id: u64,
    title: String,
    done: bool,
    created_at: Timestamp,
}

impl From<Todo> for TodoResource {
    fn from(todo: Todo) -> Self {
        Self {
            id: todo.id,
            title: todo.title,
            done: todo.done,
            created_at: todo.created_at,
        }
    }
}

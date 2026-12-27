use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Contact, User};

/// The contact fields the API exposes.
#[derive(Serialize)]
pub struct ContactResource {
    id: u64,
    name: String,
    email: String,
    created_at: Timestamp,
}

impl From<Contact> for ContactResource {
    fn from(contact: Contact) -> Self {
        Self {
            id: contact.id,
            name: contact.name,
            email: contact.email,
            created_at: contact.created_at,
        }
    }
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

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Bookmark, User};

/// The bookmark fields the API exposes.
#[derive(Serialize)]
pub struct BookmarkResource {
    id: u64,
    title: String,
    url: String,
    created_at: Timestamp,
}

impl From<Bookmark> for BookmarkResource {
    fn from(bookmark: Bookmark) -> Self {
        Self {
            id: bookmark.id,
            title: bookmark.title,
            url: bookmark.url,
            created_at: bookmark.created_at,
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

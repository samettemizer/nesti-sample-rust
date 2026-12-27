use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Announcement, User};

/// The announcement fields the API exposes.
#[derive(Serialize)]
pub struct AnnouncementResource {
    id: u64,
    title: String,
    message: String,
    created_at: Timestamp,
}

impl From<Announcement> for AnnouncementResource {
    fn from(announcement: Announcement) -> Self {
        Self {
            id: announcement.id,
            title: announcement.title,
            message: announcement.message,
            created_at: announcement.created_at,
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

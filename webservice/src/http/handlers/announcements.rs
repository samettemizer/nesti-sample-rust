use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::resources::AnnouncementResource;
use crate::models::Announcement;

#[laravel::input(fills = Announcement)]
#[validate(authenticated)]
pub struct StoreAnnouncement {
    #[validate(required, max_length(150))]
    title: String,
    #[validate(required)]
    message: String,
}

/// Large enough to return every announcement on a single page.
const ALL_ON_ONE_PAGE: u64 = u32::MAX as u64;

/// List all announcements, newest first.
pub async fn index() -> laravel::Result<Json<Value>> {
    let announcements = Announcement::query()
        .order_by(Announcement::created_at.desc())
        .order_by(Announcement::id.desc())
        .paginate(ALL_ON_ONE_PAGE)
        .await?
        .map(AnnouncementResource::from);

    Ok(Json(json!({ "data": announcements.items() })))
}

pub async fn store(form: Valid<StoreAnnouncement>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let announcement = create!(Announcement {
        title: form.title.clone(),
        message: form.message.clone(),
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": AnnouncementResource::from(announcement) })),
    ))
}

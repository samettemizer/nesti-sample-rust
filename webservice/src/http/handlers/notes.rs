use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::resources::NoteResource;
use crate::models::Note;

#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct StoreNote {
    #[validate(required, max_length(120))]
    title: String,
    body: Option<String>,
}

/// List the notes, newest first.
pub async fn index() -> laravel::Result<Json<Value>> {
    let notes = Note::query()
        .order_by(Note::created_at.desc())
        .order_by(Note::id.desc())
        .paginate(10)
        .await?
        .map(NoteResource::from);

    Ok(Json(json!({
        "data": notes.items(),
        "links": {
            "prev": notes.previous_page_url(),
            "next": notes.next_page_url(),
        },
        "meta": {
            "current_page": notes.current_page(),
            "last_page": notes.last_page(),
            "per_page": notes.per_page(),
            "total": notes.total(),
        },
    })))
}

pub async fn store(Valid(form): Valid<StoreNote>) -> laravel::Result<(StatusCode, Json<Value>)> {
    let note = create!(Note {
        title: form.title,
        body: form.body,
    })
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "data": NoteResource::from(note) }))))
}

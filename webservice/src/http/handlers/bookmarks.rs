use laravel::auth::Auth;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::resources::BookmarkResource;
use crate::models::{Bookmark, User};

#[laravel::input(fills = Bookmark)]
#[validate(authenticated)]
pub struct StoreBookmark {
    #[validate(required, max_length(100))]
    title: String,
    #[validate(required, url)]
    url: String,
}

/// List the signed-in user's bookmarks, newest first.
pub async fn index(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    let user = auth.user().await?.or_abort(401)?;
    let bookmarks: Vec<BookmarkResource> = Bookmark::query()
        .filter(Bookmark::user_id.eq(user.id))
        .order_by(Bookmark::created_at.desc())
        .order_by(Bookmark::id.desc())
        .get()
        .await?
        .into_iter()
        .map(BookmarkResource::from)
        .collect();

    Ok(Json(json!({ "data": bookmarks })))
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<StoreBookmark>) -> laravel::Result<Created<Value>> {
    let user = auth.user().await?.or_abort(401)?;
    let bookmark = create!(Bookmark {
        user_id: user.id,
        ..input
    })
    .await?;

    Ok(Created(json!({ "data": BookmarkResource::from(bookmark) })))
}

pub async fn destroy(auth: Auth<User>, bookmark: Bookmark) -> laravel::Result<NoContent> {
    let user = auth.user().await?.or_abort(401)?;
    if bookmark.user_id != user.id {
        return Err(laravel::abort(403));
    }

    bookmark.delete().await?;

    Ok(NoContent)
}

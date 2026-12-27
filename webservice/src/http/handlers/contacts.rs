use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::resources::ContactResource;
use crate::models::{Contact, ContactPolicy, User};

#[laravel::input(fills = Contact)]
#[validate(authenticated)]
pub struct ContactInput {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, email, max_length(255))]
    email: String,
}

/// List the signed-in user's contacts, sorted by name.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let contacts: Vec<ContactResource> = Contact::query()
        .filter(Contact::user_id.eq(user.id))
        .order_by(Contact::name)
        .order_by(Contact::id)
        .get()
        .await?
        .into_iter()
        .map(ContactResource::from)
        .collect();

    Ok(Json(json!({ "data": contacts })))
}

/// Create a contact owned by the signed-in user.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ContactInput>,
) -> laravel::Result<Created<Value>> {
    let contact = create!(Contact {
        user_id: user.id,
        ..input
    })
    .await?;

    Ok(Created(json!({ "data": ContactResource::from(contact) })))
}

/// Change the name and e-mail address of one of the signed-in user's contacts.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut contact: Contact,
    Valid(input): Valid<ContactInput>,
) -> laravel::Result<Json<Value>> {
    if !ContactPolicy::update(&user, &contact) {
        return Err(laravel::abort(403));
    }

    update!(contact { ..input }).await?;

    Ok(Json(json!({ "data": ContactResource::from(contact) })))
}

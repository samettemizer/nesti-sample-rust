use laravel::model::update;
use laravel::prelude::*;

use crate::http::resources::UserResource;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(80))]
    name: String,
}

/// Update the signed-in user's own profile.
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    input: Valid<UpdateProfile>,
) -> laravel::Result<Json<UserResource>> {
    update!(user {
        name: input.name.clone()
    })
    .await?;

    Ok(Json(user.into()))
}

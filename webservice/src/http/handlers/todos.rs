use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::resources::{Data, TodoResource};
use crate::models::{Todo, TodoPolicy, User};

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct StoreTodo {
    #[validate(required, max_length(120))]
    title: String,
}

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct UpdateTodo {
    #[validate(required)]
    done: bool,
}

/// List the signed-in user's to-dos, oldest first.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<TodoResource>>>> {
    let todos = Todo::query()
        .filter(Todo::user_id.eq(user.id))
        .order_by(Todo::created_at)
        .order_by(Todo::id)
        .get()
        .await?;

    Ok(Json(Data {
        data: todos.into_iter().map(TodoResource::from).collect(),
    }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTodo>,
) -> laravel::Result<Created<Data<TodoResource>>> {
    let todo = create!(Todo {
        user_id: user.id,
        ..input
    })
    .await?;

    Ok(Created(Data { data: todo.into() }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut todo: Todo,
    Valid(input): Valid<UpdateTodo>,
) -> laravel::Result<Json<Data<TodoResource>>> {
    if !TodoPolicy::update(&user, &todo) {
        return Err(laravel::abort(403));
    }

    update!(todo { ..input }).await?;

    Ok(Json(Data { data: todo.into() }))
}

use axum::{extract::State, response::IntoResponse, Extension, Json};
use serde::Serialize;

use crate::{
    db,
    schema::{User, UserPublic},
    state::AppState,
};

#[derive(Serialize)]
struct UserResponse {
    id: String,
    name: String,
}

pub async fn current_user(Extension(current_user): Extension<User>) -> impl IntoResponse {
    Json(UserResponse {
        id: current_user.id.to_string(),
        name: current_user.name,
    })
}

pub async fn list_users(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserPublic>>, axum::http::StatusCode> {
    let users = db::list_users(&state.db)
        .await
        .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(users.into_iter().map(UserPublic::from).collect()))
}

use axum::{response::IntoResponse, Extension, Json};
use serde::Serialize;

use crate::schema::User;

#[derive(Serialize)]
struct UserResponse {
    id: String,
    email: String,
}

pub async fn hello(Extension(current_user): Extension<User>) -> impl IntoResponse {
    Json(UserResponse {
        id: current_user.id,
        email: current_user.email,
    })
}

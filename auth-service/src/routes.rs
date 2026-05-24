use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::{auth, services};

pub fn app() -> Router {
    Router::new()
        // Auth routes
        .route("/signin", post(auth::sign_in))
        // Protected routes
        .route("/protected", get(services::hello))
        .route_layer(middleware::from_fn(auth::authorize))
}

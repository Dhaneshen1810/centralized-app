use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

use crate::{auth, services, state::AppState};

pub fn app(pool: PgPool) -> Router {
    let state = AppState { db: pool };

    let public = Router::new()
        .route("/signup", post(auth::sign_up))
        .route("/users", get(services::list_users))
        .route("/signin", post(auth::sign_in));

    let protected = Router::new()
        .route("/protected", get(services::hello))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::authorize,
        ));

    public.merge(protected).with_state(state)
}

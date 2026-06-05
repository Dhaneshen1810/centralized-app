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
        .route("/signin", post(auth::sign_in))
        .route("/token", post(auth::exchange_token));

    let protected = Router::new()
        .route("/me", get(services::current_user))
        .route("/protected", get(services::current_user))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::authorize,
        ));

    public.merge(protected).with_state(state)
}

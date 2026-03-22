mod error;
mod handler;

use axum::{
    Router, middleware,
    routing::{get, put},
};
use tower::ServiceBuilder;

use crate::api::{matrix::handler::*, state::AppState};

pub fn router(state: AppState) -> Router<AppState> {
    Router::<AppState>::new()
        .route("/_matrix/app/v1/users/:user_id", get(user))
        .route("/_matrix/app/v1/rooms/:room_id", get(room))
        .route("/_matrix/app/v1/transactions/:txn_id", put(transaction))
        .route("/users/:user_id", get(user))
        .route("/rooms/:room_id", get(room))
        .route("/transactions/:txn_id", put(transaction))
        .layer(
            ServiceBuilder::new()
                .layer(middleware::from_fn_with_state(state, validate_access_token)),
        )
}

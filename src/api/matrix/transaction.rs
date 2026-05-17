use axum::{
    Json, Router,
    routing::{get, put},
};
use ruma::api::appservice::{event::push_events, query};
use tracing::{info, warn};

use crate::{
    api::{matrix::MatrixRequest, state::StateExtractor},
    db::{portal::get_portal_by_mx_alias, puppet::get_puppet_by_mx_user_id},
    error::{Error, Result},
};

pub fn router() -> Router {
    Router::new()
        .route("/_matrix/app/v1/users/{user_id}", get(user))
        .route("/_matrix/app/v1/rooms/{room_id}", get(room))
        .route("/_matrix/app/v1/transactions/{txn_id}", put(transaction))
        .route("/users/{user_id}", get(user))
        .route("/rooms/{room_id}", get(room))
        .route("/transactions/{txn_id}", put(transaction))
}

pub async fn user(
    StateExtractor { state }: StateExtractor,
    MatrixRequest(request): MatrixRequest<query::query_user_id::v1::Request>,
) -> Result<Json<()>> {
    info!(%request.user_id, "retrive user from matrix");
    match get_puppet_by_mx_user_id(&state.pool, &request.user_id).await? {
        Some(user) => {
            info!(?user, "user exist");
            Ok(Json(()))
        }
        None => {
            warn!(%request.user_id, "user does not exist");
            Err(Error::UserNotExist(request.user_id.to_string()))
        }
    }
}

pub async fn room(
    StateExtractor { state }: StateExtractor,
    MatrixRequest(request): MatrixRequest<query::query_room_alias::v1::Request>,
) -> Result<Json<()>> {
    info!(%request.room_alias, "retrive room alias from matrix");
    match get_portal_by_mx_alias(&state.pool, &request.room_alias).await? {
        Some(portal) => {
            info!(?portal, "portal exist");
            Ok(Json(()))
        }
        None => {
            warn!(%request.room_alias,"room alias does not exist");
            Err(Error::RoomNotExist(request.room_alias.to_string()))
        }
    }
}

pub async fn transaction(
    StateExtractor { state }: StateExtractor,
    MatrixRequest(request): MatrixRequest<push_events::v1::Request>,
) -> Result<Json<()>> {
    // TODO(xylonx): implment the transaction relay
    Ok(Json(()))
}

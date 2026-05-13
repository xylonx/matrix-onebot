use axum::{
    Extension, RequestExt, Router,
    body::Bytes,
    extract::{FromRequest, FromRequestParts, Json, Path, Request},
    http,
    middleware::{self, Next},
    response::{ErrorResponse, IntoResponse, Response},
    routing::{get, put},
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use ruma::api::{
    IncomingRequest,
    appservice::{event::push_events, query},
};
use tower::ServiceBuilder;
use tracing::error;

use crate::api::state::{AppState, StateExtractor};

pub fn router() -> Router {
    Router::new()
        .route("/_matrix/app/v1/users/:user_id", get(user))
        .route("/_matrix/app/v1/rooms/:room_id", get(room))
        .route("/_matrix/app/v1/transactions/:txn_id", put(transaction))
        .route("/users/:user_id", get(user))
        .route("/rooms/:room_id", get(room))
        .route("/transactions/:txn_id", put(transaction))
        .route_layer(ServiceBuilder::new().layer(middleware::from_fn(validate_access_token)))
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MatrixRequest<T>(T);

impl<S, T> FromRequest<S> for MatrixRequest<T>
where
    S: Send + Sync,
    T: IncomingRequest,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let (mut parts, body) = req.into_parts();
        let path_params = Path::<Vec<String>>::from_request_parts(&mut parts, state)
            .await
            .map_err(IntoResponse::into_response)?;
        let bytes = Bytes::from_request(http::Request::new(body), state)
            .await
            .map_err(IntoResponse::into_response)?;
        let http_request = http::Request::from_parts(parts, bytes);

        let request = T::try_from_http_request(http_request, &path_params).map_err(|e| {
            error!("Failed to convert http request to Matrix request: {}", e);
            http::StatusCode::BAD_REQUEST.into_response()
        })?;

        Ok(Self(request))
    }
}

#[derive(Debug, FromRequestParts)]
struct AuthHeaderExtractor {
    state: Extension<AppState>,
    bearer: TypedHeader<Authorization<Bearer>>,
}

pub async fn validate_access_token(
    mut req: Request,
    next: Next,
) -> Result<Response, ErrorResponse> {
    let AuthHeaderExtractor { state, bearer } = req.extract_parts::<AuthHeaderExtractor>().await?;
    let token = bearer.token();
    if token.is_empty() || token != state.hs_token {
        let status_code = http::StatusCode::UNAUTHORIZED;
        let message = serde_json:: json!({
            "code": status_code.as_u16(),
            "message": "UNAUTHORIZED",
        });
        return Err((status_code, Json(message)).into());
    }
    Ok(next.run(req).await)
}

pub async fn user(
    MatrixRequest(request): MatrixRequest<query::query_user_id::v1::Request>,
) -> impl IntoResponse {
    // if let Some(user_exists) = appservice.event_handler.users.lock().await.as_mut() {
    //     if user_exists(appservice.clone(), request).await {
    //         Ok(Json(EmptyObject {}))
    //     } else {
    //         Err(StatusCode::NOT_FOUND)
    //     }
    // } else {
    //     Ok(Json(EmptyObject {}))
    // }
}

pub async fn room(
    StateExtractor { state }: StateExtractor,
    MatrixRequest(request): MatrixRequest<query::query_room_alias::v1::Request>,
) {
    // if let Some(room_exists) = appservice.event_handler.rooms.lock().await.as_mut() {
    //     if room_exists(appservice.clone(), request).await {
    //         Ok(Json(&EmptyObject {}))
    //     } else {
    //         Err(StatusCode::NOT_FOUND)
    //     }
    // } else {
    //     Ok(Json(&EmptyObject {}))
    // }
}
pub async fn transaction(
    StateExtractor { state }: StateExtractor,
    MatrixRequest(request): MatrixRequest<push_events::v1::Request>,
) {
    // match appservice.receive_transaction(request).await {
    //     Ok(_) => Ok(Json(&EmptyObject {})),
    //     Err(e) => {
    //         let status_code = StatusCode::INTERNAL_SERVER_ERROR;
    //         Err((
    //             status_code,
    //             Json(ErrorMessage {
    //                 code: status_code.as_u16(),
    //                 message: e.to_string(),
    //             }),
    //         ))
    //     }
    // }
}

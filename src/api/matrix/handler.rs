use axum::{
    body::Bytes,
    extract::{FromRequest, FromRequestParts, Json, Path, Request, State},
    http,
    middleware::Next,
    response::{ErrorResponse, IntoResponse, Response},
};
use ruma::api::{
    IncomingRequest,
    appservice::{event::push_events, query},
};
use tracing::error;

use crate::api::state::AppState;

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

pub async fn validate_access_token(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, ErrorResponse> {
    let bearer = format!("Bearer {}", state.hs_token);
    match req.headers().get(http::header::AUTHORIZATION) {
        Some(auth) if auth.to_str().map(|h| h == bearer).unwrap_or(false) => {
            Ok(next.run(req).await)
        }
        _ => {
            let status_code = http::StatusCode::UNAUTHORIZED;
            let message = serde_json:: json!({
                "code": status_code.as_u16(),
                "message": "UNAUTHORIZED",
            });
            Err((status_code, Json(message)).into())
        }
    }
}

pub async fn user(
    State(state): State<AppState>,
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
    State(state): State<AppState>,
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
    State(state): State<AppState>,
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

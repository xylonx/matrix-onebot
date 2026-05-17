mod media;
mod transaction;

use axum::{
    Extension, RequestExt, Router,
    body::Bytes,
    extract::{FromRequest, FromRequestParts, Path, Request},
    http,
    middleware::{self, Next},
    response::Response,
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use ruma::api::IncomingRequest;
use tower::ServiceBuilder;

use crate::{
    api::state::AppState,
    error::{Error, Result},
};

pub fn router() -> Router {
    Router::new()
        .merge(
            transaction::router().route_layer(
                ServiceBuilder::new().layer(middleware::from_fn(validate_access_token)),
            ),
        )
        .merge(
            media::router(), // Media endpoint will use matrix federation request authentication
        )
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MatrixRequest<T>(T);

impl<S, T> FromRequest<S> for MatrixRequest<T>
where
    S: Send + Sync,
    T: IncomingRequest,
{
    type Rejection = Error;

    async fn from_request(req: Request, state: &S) -> Result<Self> {
        let (mut parts, body) = req.into_parts();
        let path_params = Path::<Vec<String>>::from_request_parts(&mut parts, state).await?;
        let bytes = Bytes::from_request(http::Request::new(body), state).await?;
        let http_request = http::Request::from_parts(parts, bytes);
        let request = T::try_from_http_request(http_request, &path_params)?;
        Ok(Self(request))
    }
}

#[derive(Debug, FromRequestParts)]
#[from_request(rejection(Error))]
struct AuthHeaderExtractor {
    #[from_request(via(Extension))]
    state: AppState,
    #[from_request(via(TypedHeader))]
    bearer: Authorization<Bearer>,
}

pub async fn validate_access_token(mut req: Request, next: Next) -> Result<Response> {
    let AuthHeaderExtractor { state, bearer } = req.extract_parts::<AuthHeaderExtractor>().await?;
    let token = bearer.token();
    if token.is_empty() || token != state.hs_token {
        return Err(Error::Unauthorized("hs token does not match".to_string()));
    }
    Ok(next.run(req).await)
}

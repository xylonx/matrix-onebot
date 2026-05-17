mod v11;
mod v12;

use axum::{
    Extension, Json, RequestExt, Router,
    extract::{FromRequestParts, Path, Request},
    middleware::{self, Next},
    response::Response,
    routing::post,
};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use tracing::{error, info, instrument};
use uuid::Uuid;

use crate::{
    api::state::AppState,
    db::{
        instance::get_onebot_instance_by_protocol_id,
        schema::{OnebotInstance, OnebotProtocol},
    },
    error::{Error, Result},
};

#[derive(Debug, Clone)]
struct AuthState {
    instance: OnebotInstance,
}

#[derive(Debug, FromRequestParts)]
#[from_request(rejection(Error))]
struct AuthStateExtractor {
    #[from_request(via(Extension))]
    state: AppState,
    #[from_request(via(Extension))]
    auth: AuthState,
}

#[derive(Debug, FromRequestParts)]
#[from_request(rejection(Error))]
struct AuthHeaderExtractor {
    #[from_request(via(Extension))]
    state: AppState,
    #[from_request(via(TypedHeader))]
    bearer: Authorization<Bearer>,
}

pub fn router() -> Router {
    Router::new()
        .route("/onebot/{protocol}/{id}", post(handle_event))
        .route_layer(middleware::from_fn(extract_instance_middleware))
}

async fn extract_instance_middleware(
    AuthHeaderExtractor { state, bearer }: AuthHeaderExtractor,
    mut req: Request,
    next: Next,
) -> Result<Response> {
    let Path((protocol, ins_id)) = req.extract_parts::<Path<(OnebotProtocol, Uuid)>>().await?;
    let instance = get_onebot_instance_by_protocol_id(&state.pool, &protocol, &ins_id)
        .await?
        .ok_or(Error::InstanceNotExist(protocol, ins_id))?;

    let token = bearer.token();
    if token.is_empty() || token != instance.event_token {
        error!(%token, "Incorrect token");
        return Err(Error::IncorrectOnebotEventToken(ins_id));
    }

    tracing::Span::current().record("instance_id", tracing::field::display(ins_id));
    info!(?instance, "Insert auth state");
    req.extensions_mut().insert(AuthState { instance });

    Ok(next.run(req).await)
}

#[instrument]
async fn handle_event(auth_state_extractor: AuthStateExtractor, body: Request) -> Result<Response> {
    match auth_state_extractor.auth.instance.protocol {
        OnebotProtocol::V11 => {
            let Json(event) = body.extract().await?;
            v11::handle_event(auth_state_extractor, event).await
        }
        OnebotProtocol::V12 => {
            let Json(event) = body.extract().await?;
            v12::handle_event(auth_state_extractor, event).await
        }
    }
}

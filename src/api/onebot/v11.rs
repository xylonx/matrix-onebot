use anyhow::Result;
use axum::{
    Extension, Router,
    extract::{FromRequestParts, Request},
    http::status,
    middleware::{self, Next},
    response::{ErrorResponse, IntoResponse, Response},
    routing::post,
};
use tracing::{debug, error, info, instrument};

use crate::{api::state::AppState, service::onebot::v11};

#[derive(Debug, FromRequestParts)]
struct AuthInstanceExtractor {
    #[from_request(via(Extension))]
    pub state: AppState,
    // TODO(xylonx): onebot v11 instance
}

pub fn router() -> Router {
    Router::new()
        .route("/onebot/{id}/v11", post(handle_event))
        .route_layer(middleware::from_fn(extract_instance_middleware))
}

async fn extract_instance_middleware(mut req: Request, next: Next) -> Response {
    // TODO(xylonx): extract onebot instance from the instance id
    todo!()
}

async fn handle_event(
    AuthInstanceExtractor { state }: AuthInstanceExtractor,
    body: String,
) -> Result<Response, ErrorResponse> {
    debug!(body = body, "Received OntBot11 HTTP Request");

    let event = match serde_json::from_str::<v11::schema::Event>(&body) {
        Ok(data) => data,
        Err(e) => {
            error!(error = e.to_string(), "Failed to parse onebot11 POST body");
            return Err((status::StatusCode::BAD_REQUEST, "{}")
                .into_response()
                .into());
        }
    };

    info!(
        self_id = event.self_id,
        time = event.time.to_string(),
        "Received OntBot11 event"
    );

    match event.content {
        v11::schema::EventContent::Meta(event) => handle_meta_event(state, event).await,
        v11::schema::EventContent::Message(event) => handle_message_event(state, event).await,
        v11::schema::EventContent::Notice(event) => handle_notice_event(state, event).await,
        v11::schema::EventContent::Request => {
            error!("Request event is not supported for onebot11 now");
            // state
            //     .matrix_appservice
            //     .send_admin_message(format!(
            //         "Request event is not supported for onebot11\n{:?}",
            //         event
            //     ))
            //     .await;
        }
    };

    // (status::StatusCode::OK,).into_response()
    Ok("{}".into_response())
}

#[instrument(skip(_state))]
async fn handle_meta_event(_state: AppState, event: v11::schema::EventMeta) {
    info!("received meta event: {:?}", event)
}

#[instrument(skip(_state))]
async fn handle_message_event(_state: AppState, event: v11::schema::EventMessage) {
    info!("received message event: {:?}", event)
}

#[instrument(skip(_state))]
async fn handle_notice_event(_state: AppState, event: v11::schema::EventNotice) {
    info!("received notice event: {:?}", event)
}

use std::sync::Arc;

use axum::response::{IntoResponse, Response};
use tracing::{instrument, warn};

use crate::{
    api::state::AppState,
    db::schema::OnebotInstance,
    error::Result,
    service::onebot::v12::schema::{Event, EventContent, EventMessage, EventMeta, EventNotice},
};

pub async fn handle_event(
    state: AppState,
    instance: Arc<OnebotInstance>,
    event: Event,
) -> Result<Response> {
    match event.content {
        EventContent::Meta(event) => handle_meta_event(state, instance, event).await,
        EventContent::Message(event) => handle_message_event(state, instance, event).await,
        EventContent::Notice(event) => handle_notice_event(state, instance, event).await,
        EventContent::Request => {
            warn!(?event, "Request event is not supported for onebot v11 now");
        }
    };

    Ok(().into_response())
}

#[instrument(skip(state))]
async fn handle_meta_event(state: AppState, instance: Arc<OnebotInstance>, event: EventMeta) {}

#[instrument(skip(state))]
async fn handle_message_event(state: AppState, instance: Arc<OnebotInstance>, event: EventMessage) {
}

#[instrument(skip(state))]
async fn handle_notice_event(state: AppState, instance: Arc<OnebotInstance>, event: EventNotice) {}

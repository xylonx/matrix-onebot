use std::sync::Arc;

use axum::response::{IntoResponse, Response};
use tracing::{info, instrument, warn};

use crate::{
    api::state::AppState,
    db::schema::OnebotInstance,
    error::Result,
    handler::{portal::PortalHandler, puppet::PuppetHandler, transaction::V11TransactionHandler},
    service::onebot::v11::schema::{Event, EventContent, EventMessage, EventMeta, EventNotice},
};

pub async fn handle_event(
    state: AppState,
    instance: Arc<OnebotInstance>,
    event: Event,
) -> Result<Response> {
    match event.content {
        EventContent::Meta(event) => handle_meta_event(state, instance, event).await?,
        EventContent::Message(event) => handle_message_event(state, instance, event).await?,
        EventContent::Notice(event) => handle_notice_event(state, instance, event).await?,
        EventContent::Request => {
            warn!(?event, "Request event is not supported for onebot v11 now");
        }
    };

    Ok(().into_response())
}

#[instrument(skip(state))]
async fn handle_meta_event(
    state: AppState,
    instance: Arc<OnebotInstance>,
    event: EventMeta,
) -> Result<()> {
    Ok(())
}

#[instrument(skip(state))]
async fn handle_message_event(
    state: AppState,
    ins: Arc<OnebotInstance>,
    event: EventMessage,
) -> Result<()> {
    let puppet_handler = PuppetHandler::new(
        state.pool.clone(),
        state.matrix_appservice.clone(),
        ins.clone(),
    );
    let portal_handler = PortalHandler::new(
        state.pool.clone(),
        state.matrix_appservice.clone(),
        ins.clone(),
    );
    let transaction_handler = V11TransactionHandler::new(
        state.pool.clone(),
        state.matrix_appservice.clone(),
        ins.clone(),
    );

    match event {
        EventMessage::Private(msg) => {
            let uid = msg.user_id.to_string();
            let ghost = puppet_handler.ensure_ghost(&uid).await?;
            let portal = portal_handler.ensure_private_portal(&uid, &ghost).await?;
            transaction_handler
                .proxy_onebot_private_messages(&ghost, &portal.mx_room_id, msg)
                .await?;
        }

        EventMessage::Group(msg) => {
            let (uid, gid) = (msg.user_id.to_string(), msg.group_id.to_string());
            let ghost = puppet_handler.ensure_ghost(&uid).await?;
            let portal = portal_handler.ensure_group_portal(&gid, &ghost).await?;
            transaction_handler
                .proxy_onebot_group_messages(&ghost, &portal.mx_room_id, msg)
                .await?;
        }
    };

    Ok(())
}

#[instrument(skip(state))]
async fn handle_notice_event(
    state: AppState,
    instance: Arc<OnebotInstance>,
    event: EventNotice,
) -> Result<()> {
    info!(?event, "received event notice");
    Ok(())
}

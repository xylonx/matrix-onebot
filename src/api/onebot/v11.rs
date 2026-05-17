use axum::response::{IntoResponse, Response};
use dashmap::mapref::one::Ref;
use ruma::OwnedUserId;
use tracing::{instrument, warn};

use crate::{
    api::{onebot::AuthStateExtractor, state::AppState},
    db::{
        puppet::{get_puppet_by_mx_user_id, insert_puppet},
        schema::{OnebotInstance, Puppet},
    },
    error::Result,
    service::{
        matrix::ghost::Ghost,
        onebot::v11::schema::{Event, EventContent, EventMessage, EventMeta, EventNotice},
    },
};

pub async fn handle_event(
    AuthStateExtractor { state, auth }: AuthStateExtractor,
    event: Event,
) -> Result<Response> {
    match event.content {
        EventContent::Meta(event) => handle_meta_event(state, auth.instance, event).await?,
        EventContent::Message(event) => handle_message_event(state, auth.instance, event).await?,
        EventContent::Notice(event) => handle_notice_event(state, auth.instance, event).await?,
        EventContent::Request => {
            warn!(?event, "Request event is not supported for onebot v11 now");
        }
    };

    Ok(().into_response())
}

#[instrument(skip(state))]
async fn handle_meta_event(
    state: AppState,
    instance: OnebotInstance,
    event: EventMeta,
) -> Result<()> {
    Ok(())
}

#[instrument(skip(state))]
async fn handle_message_event(
    state: AppState,
    instance: OnebotInstance,
    event: EventMessage,
) -> Result<()> {
    match event {
        EventMessage::Private {
            message_id,
            raw_message,
            user_id,
            message,
        } => {
            let (puppet, ghost) = ensure_ghost_exist(&state, &instance, &user_id).await?;
        }
        EventMessage::Group {
            message_id,
            raw_message,
            group_id,
            user_id,
            message,
        } => {
            let ob_uid = user_id.to_string();
            let (puppet, ghost) = ensure_ghost_exist(&state, &instance, &ob_uid).await?;
        }
    }

    Ok(())
}

#[instrument(skip(state))]
async fn handle_notice_event(
    state: AppState,
    instance: OnebotInstance,
    event: EventNotice,
) -> Result<()> {
    Ok(())
}

async fn ensure_ghost_exist<'a>(
    state: &'a AppState,
    instance: &OnebotInstance,
    ob_id: &str,
) -> Result<(Puppet, Ref<'a, OwnedUserId, Ghost>)> {
    let mx_id = state
        .matrix_appservice
        .puppet_mx_user_id(&instance, ob_id)?;

    let ghost = state.matrix_appservice.new_ghost(&mx_id).await?;
    match get_puppet_by_mx_user_id(&state.pool, &mx_id).await? {
        Some(user) => Ok((user, ghost)),
        None => {
            // User does not exist. Register it first
            ghost.register().await?;
            // Then insert the puppet mapping
            let puppet = insert_puppet(&state.pool, &mx_id, &instance.platform, ob_id).await?;
            Ok((puppet, ghost))
        }
    }
}

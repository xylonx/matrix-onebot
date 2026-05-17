use std::sync::Arc;

use matrix_sdk::room::Messages;
use ruma::events::AnyTimelineEvent;

use crate::{
    error::Result,
    service::{matrix::MatrixAppService, onebot::v11::schema::Message},
};

pub struct V11MessageConverter {
    app_service: Arc<MatrixAppService>,
}

impl V11MessageConverter {
    pub fn mx_event_to_ob_message(&self, msg: AnyTimelineEvent) -> Result<Messages> {
        todo!()
    }

    // We use handle the ob messages at once since
    pub fn ob_messages_to_mx_events(&self, msg: Vec<Message>) -> Result<AnyTimelineEvent> {
        todo!()
    }
}

use std::sync::Arc;

use ruma::{OwnedTransactionId, RoomId, events::room::message::RoomMessageEventContent};
use uuid::Uuid;

use crate::{
    db::schema::OnebotInstance,
    error::Result,
    service::{
        matrix::{MatrixAppService, ghost::Ghost},
        onebot::v11,
    },
};

pub struct V11TransactionHandler {
    pool: sqlx::PgPool,
    appservice: Arc<MatrixAppService>,
    instance: Arc<OnebotInstance>,
}

impl V11TransactionHandler {
    pub fn new(
        pool: sqlx::PgPool,
        appservice: Arc<MatrixAppService>,
        instance: Arc<OnebotInstance>,
    ) -> Self {
        Self {
            pool,
            appservice,
            instance,
        }
    }

    async fn transform_onebot_messages(
        &self,
        messages: Vec<v11::schema::Message>,
    ) -> Result<Vec<RoomMessageEventContent>> {
        todo!()
    }

    async fn transform_matrix_message(
        &self,
        event: RoomMessageEventContent,
    ) -> Result<v11::schema::Message> {
        todo!()
    }

    pub async fn proxy_onebot_private_messages(
        &self,
        ghost: &Ghost,
        room_id: &RoomId,
        messages: v11::schema::EventPrivateMessage,
    ) -> Result<()> {
        let msgs = self.transform_onebot_messages(messages.message).await?;
        for msg in msgs {
            let txn_id = OwnedTransactionId::from(Uuid::new_v4().to_string());
            // TODO(xylonx): persist transaction status
            ghost.send_room_message(room_id, &txn_id, msg).await?;
        }
        Ok(())
    }

    pub async fn proxy_onebot_group_messages(
        &self,
        ghost: &Ghost,
        room_id: &RoomId,
        messages: v11::schema::EventGroupMessage,
    ) -> Result<()> {
        let msgs = self.transform_onebot_messages(messages.message).await?;
        for msg in msgs {
            let txn_id = OwnedTransactionId::from(Uuid::new_v4().to_string());
            // TODO(xylonx): persist transaction status
            ghost.send_room_message(room_id, &txn_id, msg).await?;
        }
        Ok(())
    }
}

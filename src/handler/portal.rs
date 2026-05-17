use std::sync::Arc;

use tracing::{info, warn};

use crate::{
    db::{
        portal::{get_portal_by_onebot_id, insert_portal},
        schema::{OnebotInstance, OnebotProtocol, OnebotRoomType, Portal},
    },
    error::Result,
    service::{
        matrix::{MatrixAppService, ghost::Ghost},
        onebot::{v11, v12},
    },
};

pub struct PortalHandler {
    pool: sqlx::PgPool,
    appservice: Arc<MatrixAppService>,
    instance: Arc<OnebotInstance>,
}

impl PortalHandler {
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

    pub async fn get_private_chat_name(&self, uid: &str) -> Result<String> {
        match self.instance.protocol {
            OnebotProtocol::V11 => {
                let client = v11::Client::new(
                    self.instance.endpoint.clone(),
                    self.instance.action_token.clone(),
                )?;
                Ok(client.get_user_info(uid.parse()?).await?.nickname)
            }
            OnebotProtocol::V12 => {
                let client = v12::Client::new(
                    self.instance.endpoint.clone(),
                    self.instance.action_token.clone(),
                )?;
                Ok(client.get_user_info(uid.to_string()).await?.user_name)
            }
        }
    }

    pub async fn get_group_chat_name(&self, id: &str) -> Result<String> {
        match self.instance.protocol {
            OnebotProtocol::V11 => {
                let client = v11::Client::new(
                    self.instance.endpoint.clone(),
                    self.instance.action_token.clone(),
                )?;
                Ok(client.get_group_info(id.parse()?).await?.group_name)
            }
            OnebotProtocol::V12 => {
                let client = v12::Client::new(
                    self.instance.endpoint.clone(),
                    self.instance.action_token.clone(),
                )?;
                Ok(client.get_group_info(id.to_string()).await?.group_name)
            }
        }
    }

    // The init user should contains the ghost and the owner
    pub async fn ensure_private_portal(&self, id: &str, ghost: &Ghost) -> Result<Portal> {
        if let Some(p) = get_portal_by_onebot_id(&self.pool, &self.instance.platform, &id).await? {
            return Ok(p);
        };

        info!(%id, "Private portal does not exist. create it");
        let sender = self.appservice.sender().await?;
        let alias = self.appservice.portal_mx_room_alias(&self.instance, id)?;

        let name = match self.get_private_chat_name(id).await {
            Ok(name) => name,
            Err(e) => {
                warn!(%e, %id, "Failed to get private chat name from onebot. fallback to uid");
                id.to_string()
            }
        };

        let invites = vec![self.instance.owner_id.clone(), ghost.user_id.clone()];
        let room_id = sender
            .create_room(invites, &alias, Some(name), true)
            .await?;
        ghost.join_room(&room_id).await?;

        Ok(insert_portal(
            &self.pool,
            &room_id,
            &alias,
            &self.instance.platform,
            id,
            OnebotRoomType::Private,
        )
        .await?)
    }

    pub async fn ensure_group_portal(&self, id: &str, ghost: &Ghost) -> Result<Portal> {
        if let Some(p) = get_portal_by_onebot_id(&self.pool, &self.instance.platform, id).await? {
            return Ok(p);
        };

        info!(%id, "Group portal does not exist for onebot group. create it");
        let sender = self.appservice.sender().await?;
        let alias = self.appservice.portal_mx_room_alias(&self.instance, id)?;

        let name = match self.get_group_chat_name(id).await {
            Ok(name) => name,
            Err(e) => {
                warn!(%e, %id, "Failed to get group chat name from onebot. fallback to group id");
                id.to_string()
            }
        };

        let invites = vec![self.instance.owner_id.clone(), ghost.user_id.clone()];
        let room_id = sender
            .create_room(invites, &alias, Some(name), true)
            .await?;
        ghost.join_room(&room_id).await?;

        Ok(insert_portal(
            &self.pool,
            &room_id,
            &alias,
            &self.instance.platform,
            id,
            OnebotRoomType::Private,
        )
        .await?)
    }
}

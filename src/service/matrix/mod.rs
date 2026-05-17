pub mod ghost;
mod namespace_cache;

use std::{str::FromStr, sync::Arc};

use dashmap::{DashMap, mapref::one::Ref};
use reqwest::Url;
use ruma::{
    OwnedDeviceId, OwnedRoomAliasId, OwnedServerName, OwnedUserId, UserId,
    api::appservice::Namespaces,
};
use tracing::{info, instrument, warn};

use crate::{
    db::schema::OnebotInstance,
    error::{Error, Result},
    service::matrix::{ghost::Ghost, namespace_cache::NamespacesCache},
};

#[derive(Debug, Clone)]
pub struct MatrixAppService {
    homeserver_url: Url,
    as_token: String,
    server_name: OwnedServerName,
    device_id: OwnedDeviceId,
    sender_id: OwnedUserId,
    user_prefix: String,
    room_alias_prefix: String,
    namespaces: NamespacesCache,
    ghosts: Arc<DashMap<OwnedUserId, Ghost>>,
}

impl MatrixAppService {
    pub fn new(
        homeserver_url: Url,
        server_name: OwnedServerName,
        as_token: impl ToString,
        device_id: OwnedDeviceId,
        sender_localpart: impl ToString,
        user_prefix: impl ToString,
        room_alias_prefix: impl ToString,
        namespaces: Namespaces,
    ) -> Result<Self> {
        let sender_id = UserId::parse_with_server_name(sender_localpart.to_string(), &server_name)?;
        Ok(Self {
            homeserver_url,
            server_name,
            as_token: as_token.to_string(),
            device_id,
            sender_id,
            user_prefix: user_prefix.to_string(),
            room_alias_prefix: room_alias_prefix.to_string(),
            namespaces: namespaces.try_into()?,
            ghosts: Arc::new(DashMap::new()),
        })
    }

    #[instrument(skip(self))]
    fn is_user_id_in_namespace(&self, id: &str) -> bool {
        self.namespaces.users.iter().any(|ns| ns.regex.is_match(id))
    }

    #[instrument(skip(self))]
    fn is_alias_in_namespace(&self, alias: &str) -> bool {
        self.namespaces
            .aliases
            .iter()
            .any(|ns| ns.regex.is_match(alias))
    }
    #[instrument(skip(self))]
    fn is_room_id_in_namespace(&self, id: &str) -> bool {
        self.namespaces.rooms.iter().any(|ns| ns.regex.is_match(id))
    }

    #[instrument(skip(self))]
    pub async fn new_ghost(&self, id: &UserId) -> Result<Ref<'_, OwnedUserId, Ghost>> {
        if !self.is_user_id_in_namespace(id.as_str()) {
            warn!(user_id = id.as_str(), "UserID is not in the namespace");
            return Err(Error::UserNotInNamespace(id.to_string()));
        }

        let owned_user_id = id.to_owned();
        let ghost = match self.ghosts.entry(owned_user_id) {
            dashmap::Entry::Occupied(e) => e.into_ref(),
            dashmap::Entry::Vacant(e) => {
                let ghost = Ghost::new(
                    self.homeserver_url.clone(),
                    self.server_name.clone(),
                    self.device_id.clone(),
                    self.as_token.clone(),
                    id.to_owned(),
                )
                .await?;
                info!(%id, "Create a ghost client and cache it");
                e.insert(ghost)
            }
        };

        Ok(ghost.downgrade())
    }

    pub fn sender_id(&self) -> OwnedUserId {
        self.sender_id.clone()
    }

    pub async fn sender(&self) -> Result<Ref<'_, OwnedUserId, Ghost>> {
        self.new_ghost(&self.sender_id).await
    }

    #[instrument]
    pub fn puppet_mx_user_id(
        &self,
        instance: &OnebotInstance,
        onebot_user_id: &str,
    ) -> Result<OwnedUserId> {
        let user_id = format!(
            "@{}{}_{}:{}",
            self.user_prefix, instance.platform, onebot_user_id, self.server_name
        );
        let id = OwnedUserId::from_str(&user_id)?;
        id.validate_strict()?;
        info!(onebot_user_id, ?instance.protocol, mx_user_id = %id, "convert onebot user id to mx user id");
        Ok(id)
    }

    #[instrument]
    pub fn portal_mx_room_alias(
        &self,
        instance: &OnebotInstance,
        onebot_id: &str,
    ) -> Result<OwnedRoomAliasId> {
        let room_alias_id = format!(
            "#{}{}_{}:{}",
            self.room_alias_prefix, instance.platform, onebot_id, self.server_name
        );
        let id = OwnedRoomAliasId::from_str(&room_alias_id)?;
        info!(onebot_id, ?instance.protocol, mx_room_alias = %id, "convert onebot id to mx room alias");
        Ok(id)
    }
}

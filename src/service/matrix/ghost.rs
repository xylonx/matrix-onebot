use matrix_sdk::{
    AuthSession, Client, SessionMeta, SessionTokens, authentication::matrix::MatrixSession,
    config::RequestConfig,
};
use reqwest::Url;
use ruma::{
    MxcUri, OwnedDeviceId, OwnedRoomId, OwnedServerName, OwnedUserId, RoomAliasId, RoomId,
    TransactionId,
    api::client::{
        account::register, alias::get_alias, error::ErrorKind, message::send_message_event,
        room::create_room, state::send_state_event,
    },
    assign,
    events::room::{
        avatar::RoomAvatarEventContent, message::RoomMessageEventContent,
        name::RoomNameEventContent,
    },
    serde::Raw,
};
use tracing::{error, info, instrument, warn};

use crate::error::{Error, Result};

#[derive(Debug)]
pub struct Ghost {
    pub server_name: OwnedServerName,
    pub device_id: OwnedDeviceId,
    pub user_id: OwnedUserId,
    pub client: Client,
}

impl Ghost {
    pub async fn new(
        hs_url: Url,
        server_name: OwnedServerName,
        device_id: OwnedDeviceId,
        as_token: String,
        id: OwnedUserId,
    ) -> Result<Self> {
        let session = AuthSession::Matrix(MatrixSession {
            meta: SessionMeta {
                user_id: id.to_owned(),
                device_id: device_id.clone(),
            },
            tokens: SessionTokens {
                access_token: as_token.clone(),
                refresh_token: Some(as_token.clone()),
            },
        });
        let client = Client::builder()
            .homeserver_url(hs_url)
            // Force auth to make as_token works
            .request_config(RequestConfig::new().force_auth())
            .build()
            .await
            .map_err(Box::new)?;
        client.restore_session(session).await?;
        Ok(Self {
            server_name,
            device_id,
            user_id: id,
            client,
        })
    }

    #[instrument(skip(self))]
    pub async fn register(&self) -> Result<()> {
        let localpart = self.user_id.localpart();
        let request = assign!(register::v3::Request::new(), {
            username: Some(localpart.to_owned()),
            device_id: Some(self.device_id.clone()),
            login_type: Some(register::LoginType::ApplicationService),
        });

        // manually exclude user exist error
        let response = match self
            .client
            .send(request)
            .with_request_config(RequestConfig::new().force_auth())
            .await
        {
            Ok(response) => response,
            Err(e)
                if e.client_api_error_kind()
                    .is_some_and(|e| e == &ErrorKind::UserInUse) =>
            {
                warn!(%self.user_id, "Register failed: user exists");
                return Ok(());
            }

            Err(e) => return Err(e.into()),
        };

        if response.user_id != self.user_id {
            error!(
                request_user_id = self.user_id.as_str(),
                response_user_id = response.user_id.as_str(),
                "Registered user is not equal to requested user id"
            );
            return Err(Error::UnmatchedId(
                self.user_id.to_string(),
                response.user_id.to_string(),
            ));
        }
        Ok(())
    }

    #[instrument(skip(self))]
    pub async fn create_room(
        &self,
        invite: Vec<OwnedUserId>,
        alias: &RoomAliasId,
        name: Option<String>,
        is_direct: bool,
    ) -> Result<OwnedRoomId> {
        let creation_content = assign!(create_room::v3::CreationContent::new(), {
            additional_creators: invite.clone(),
        });
        let request = assign!(create_room::v3::Request::new(), {
            creation_content: Some(Raw::new(&creation_content)?),
            preset: Some(create_room::v3::RoomPreset::TrustedPrivateChat),
            room_version: Some(ruma::RoomVersionId::V12),
            invite,
            name,
            is_direct,
            room_alias_name: Some(alias.alias().to_string()),
        });
        match self.client.send(request).await {
            Ok(response) => Ok(response.room_id),
            Err(e)
                if e.client_api_error_kind()
                    .is_some_and(|e| e == &ErrorKind::RoomInUse) =>
            {
                warn!(%alias, "room is in use. Will get room by alias");
                self.get_room_by_alias(alias).await
            }
            Err(e) => Err(e.into()),
        }
        // Ok(response.room_id)
    }

    pub async fn get_room_by_alias(&self, alias: &RoomAliasId) -> Result<OwnedRoomId> {
        let request = get_alias::v3::Request::new(alias.to_owned());
        let response = self.client.send(request).await?;
        Ok(response.room_id)
    }

    #[instrument(skip(self))]
    pub async fn join_room(&self, room_id: &RoomId) -> Result<()> {
        self.client.join_room_by_id(room_id).await?;
        info!(
            room_id = room_id.as_str(),
            user_id = self.user_id.as_str(),
            "join room"
        );
        Ok(())
    }

    pub async fn update_room_name(&self, room_id: &RoomId, name: &str) -> Result<()> {
        let content = RoomNameEventContent::new(name.to_string());
        let request = send_state_event::v3::Request::new(
            room_id.to_owned(),
            &ruma::events::EmptyStateKey,
            &content,
        )?;
        let response = self.client.send(request).await?;
        info!(%response.event_id, %room_id, name, "update room name");
        Ok(())
    }

    pub async fn update_room_avatar(&self, room_id: &RoomId, avatar: &MxcUri) -> Result<()> {
        let content = assign!(RoomAvatarEventContent::new(), {
            url: Some(avatar.to_owned()),
        });
        let request = send_state_event::v3::Request::new(
            room_id.to_owned(),
            &ruma::events::EmptyStateKey,
            &content,
        )?;
        let response = self.client.send(request).await?;
        info!(%response.event_id, %room_id, %avatar, "update room avatar");
        Ok(())
    }

    pub async fn send_room_message(
        &self,
        room_id: &RoomId,
        txn_id: &TransactionId,
        c: RoomMessageEventContent,
    ) -> Result<()> {
        let req = send_message_event::v3::Request::new(room_id.to_owned(), txn_id.to_owned(), &c)?;
        let response = self.client.send(req).await?;
        info!(%response.event_id, %room_id, %txn_id, "send room message");
        Ok(())
    }
}

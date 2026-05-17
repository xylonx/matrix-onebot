use matrix_sdk::{
    AuthSession, Client, SessionMeta, SessionTokens, authentication::matrix::MatrixSession,
    config::RequestConfig,
};
use reqwest::Url;
use ruma::{
    OwnedDeviceId, OwnedRoomId, OwnedServerName, OwnedUserId, RoomId,
    api::client::{account::register, room::create_room},
    assign,
    serde::Raw,
};
use tracing::{error, info, instrument};

use crate::error::{Error, Result};

#[derive(Debug)]
pub struct Ghost {
    server_name: OwnedServerName,
    device_id: OwnedDeviceId,
    user_id: OwnedUserId,
    client: Client,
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
            .await?;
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

        // TODO(xylonx): manually exclude user exist error
        let response = self
            .client
            .send(request)
            // .with_request_config(RequestConfig::new().force_auth())
            .await?;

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
        name: Option<String>,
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
        });
        let response = self.client.send(request).await?;
        Ok(response.room_id)
    }

    #[instrument(skip(self))]
    pub async fn join_room(&self, room_id: &RoomId, invite: Vec<OwnedUserId>) -> Result<()> {
        self.client.join_room_by_id(room_id).await?;
        info!(
            room_id = room_id.as_str(),
            user_id = self.user_id.as_str(),
            "join room"
        );
        Ok(())
    }

    pub async fn update_room_info(&self, room_id: &RoomId) {}
}

use std::sync::Arc;

use anyhow::{Ok, Result, bail};
use dashmap::{DashMap, mapref::one::Ref};
use matrix_sdk::{
    AuthSession, Client, HttpError, SessionMeta, SessionTokens,
    authentication::matrix::MatrixSession, config::RequestConfig,
};
use regex::Regex;
use reqwest::Url;
use ruma::{
    OwnedDeviceId, OwnedRoomId, OwnedServerName, OwnedUserId, UserId,
    api::{
        appservice::{Namespace, Namespaces},
        client::{account::register, room::create_room, session::login},
    },
    assign,
    serde::Raw,
};
use tracing::{debug, error, info, instrument, warn};

const ADMIN_LOCALPART: &str = "mx_ob_admin";

#[derive(Debug, Clone)]
pub struct MatrixClient {
    homeserver_url: Url,
    as_token: String,
    server_name: OwnedServerName,
    device_id: OwnedDeviceId,

    namespaces: NamespacesCache,

    ghosts: Arc<DashMap<OwnedUserId, matrix_sdk::Client>>,
}

// Replaced by matrix sdk client
impl MatrixClient {
    pub async fn new(
        homeserver_url: Url,
        server_name: OwnedServerName,
        as_token: String,
        device_id: OwnedDeviceId,
        namespaces: Namespaces,
    ) -> Result<Self> {
        Ok(Self {
            homeserver_url,
            server_name,
            as_token,
            device_id,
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
    async fn new_login_session(&self, id: &UserId, client: &Client) -> Result<AuthSession> {
        let login_info =
            login::v3::LoginInfo::ApplicationService(login::v3::ApplicationService::new(
                ruma::api::client::uiaa::UserIdentifier::UserIdOrLocalpart(id.to_string()),
            ));
        let request = assign!(login::v3::Request::new(login_info), {
            device_id: Some(self.device_id.clone()),
            initial_device_display_name: None,
        });
        let response = client.send(request).await?;
        let session = MatrixSession::from(&response);
        Ok(AuthSession::Matrix(session))
    }

    #[instrument(skip(self))]
    fn new_ghost_session(&self, id: &UserId) -> AuthSession {
        AuthSession::Matrix(MatrixSession {
            meta: SessionMeta {
                user_id: id.to_owned(),
                device_id: self.device_id.clone(),
            },
            tokens: SessionTokens {
                access_token: self.as_token.clone(),
                refresh_token: Some(self.as_token.clone()),
            },
        })
    }

    #[instrument(skip(self))]
    async fn new_login_client(&self, id: &UserId) -> Result<Client> {
        let client = Client::new(self.homeserver_url.clone()).await?;
        let session = self.new_login_session(id, &client).await?;
        client.restore_session(session).await?;
        Ok(client)
    }

    #[instrument(skip(self))]
    async fn new_ghost_client(&self, id: &UserId) -> Result<Client> {
        let client = Client::new(self.homeserver_url.clone()).await?;
        let session = self.new_ghost_session(id);
        client.restore_session(session).await?;
        Ok(client)
    }

    #[instrument(skip(self))]
    pub async fn get_or_new_ghost(&self, id: &UserId) -> Result<Ref<'_, OwnedUserId, Client>> {
        if !self.is_user_id_in_namespace(id.as_str()) {
            warn!(user_id = id.as_str(), "UserID is not in the namespace");
            bail!("UserID '{}' is not in the namespace", id.as_str());
        }

        let owned_user_id = id.to_owned();
        let client = match self.ghosts.entry(owned_user_id) {
            dashmap::Entry::Occupied(e) => e.into_ref(),
            dashmap::Entry::Vacant(e) => e.insert(self.new_ghost_client(id).await?),
        };

        Ok(client.downgrade())
    }

    pub async fn register_ghost(
        &self,
        localpart: String,
        init_display_name: Option<String>,
    ) -> Result<Ref<'_, OwnedUserId, Client>> {
        let ghost_id = UserId::parse_with_server_name(localpart.as_str(), &self.server_name)?;
        let client = self.get_or_new_ghost(&ghost_id).await?;

        let request = assign!(register::v3::Request::new(), {
            username: Some(localpart.clone()),
            device_id: Some(self.device_id.clone()),
            initial_device_display_name: init_display_name,
            login_type: Some(register::LoginType::ApplicationService),
        });
        let response = client
            .send(request)
            .with_request_config(RequestConfig::new().force_auth())
            .await?;

        if response.user_id != ghost_id {
            error!(
                request_user_id = ghost_id.as_str(),
                response_user_id = response.user_id.as_str(),
                "Registered user is not equal to requested user id"
            );
            error!(key = ghost_id.as_str(), "Deleting client cache");
            self.ghosts.remove(&ghost_id);
            error!(key = ghost_id.as_str(), "Finished delete client cache");

            bail!("Registered user is not equal to requested user id");
        }

        Ok(client)
    }

    #[instrument(skip(self))]
    pub async fn register_admin_ghost(&self) -> Result<Ref<'_, OwnedUserId, Client>> {
        self.register_ghost(
            ADMIN_LOCALPART.to_string(),
            Some("Matrix Onebot Admin Room".to_string()),
        )
        .await
    }

    #[instrument(skip(self))]
    pub async fn get_or_new_admin(&self) -> Result<Ref<'_, OwnedUserId, Client>> {
        let admin_id = UserId::parse_with_server_name(ADMIN_LOCALPART, &self.server_name)?;
        self.get_or_new_ghost(&admin_id).await
    }

    #[instrument(skip(self))]
    pub async fn send_admin_message(&self, message: String) {
        // self.admin.send(request)
        debug!("Send message to matrix admin room: {message}");
    }

    #[instrument(skip(self))]
    pub async fn create_room(
        &self,
        client: Client,
        invite: Vec<OwnedUserId>,
        name: Option<String>,
    ) -> Result<OwnedRoomId> {
        let request = assign!(create_room::v3::Request::new(), { invite, name });
        let response = client.send(request).await?;
        Ok(response.room_id)
    }

    pub async fn create_admin_room(&self) -> Result<()> {
        // ruma::api::client::message::send_message_event::v3::Request::new(room_id, txn_id, content);
        let request = ruma::api::client::room::create_room::v3::Request::new();
        // ruma::events::message::MessageEvent::Original();
        Ok(())
    }
    //
    //
    // pub fn register_room(&self);
    //
    // pub fn add_user_to_room(&self);
    //
    // pub fn remove_user_to_room(&self);
}

#[cfg(test)]
mod test {
    use reqwest::Url;
    use ruma::{
        OwnedDeviceId, ServerName,
        api::appservice::{Namespace, Namespaces},
        assign, owned_device_id, owned_server_name, owned_user_id,
    };
    use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

    use crate::service::matrix::MatrixClient;

    #[tokio::test]
    async fn test_register() {
        let console = fmt::Layer::new().with_writer(std::io::stdout).pretty();
        tracing_subscriber::registry()
            .with(console)
            .with(EnvFilter::from_default_env())
            .init();

        let namespace = assign!(Namespaces::new(), {
            users: vec![Namespace::new(false, "@mx_ob_.*".to_string())],
        });

        let client = MatrixClient::new(
            "http://matrix.xylonx.dev:8448".parse().unwrap(),
            owned_server_name!("matrix.xylonx.dev"),
            "0fe72faf4f59e49d114b150ead39c1ab".to_string(),
            owned_device_id!("mx_ob_test_device_id"),
            namespace,
        )
        .await
        .unwrap();

        let admin = client.get_or_new_admin().await.unwrap();
        client.create_room(admin.value(), vec![owned_user_id!("@admin")], Some("test1".to_string()))
        let account = admin.account();
        println!("{:?}", account);
    }
}

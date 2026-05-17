pub mod ghost;
mod namespace_cache;

use std::{str::FromStr, sync::Arc};

use dashmap::{DashMap, mapref::one::Ref};
use reqwest::Url;
use ruma::{OwnedDeviceId, OwnedServerName, OwnedUserId, UserId, api::appservice::Namespaces};
use tracing::{instrument, warn};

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
    sender_localpart: String,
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
        Ok(Self {
            homeserver_url,
            server_name,
            as_token: as_token.to_string(),
            device_id,
            sender_localpart: sender_localpart.to_string(),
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
        // let id = UserId::parse_with_server_name(localpart, &self.server_name)?;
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
                e.insert(ghost)
            }
        };

        Ok(ghost.downgrade())
    }

    pub fn sender_id(&self) -> Result<OwnedUserId> {
        Ok(UserId::parse_with_server_name(
            self.sender_localpart.as_ref(),
            &self.server_name,
        )?)
    }

    pub async fn admin(&self) -> Result<Ref<'_, OwnedUserId, Ghost>> {
        let sender_id = self.sender_id()?;
        self.new_ghost(&sender_id).await
    }

    pub fn puppet_mx_user_id(
        &self,
        instance: &OnebotInstance,
        onebot_user_id: impl ToString,
    ) -> Result<OwnedUserId> {
        let user_id = format!(
            "@{}{}_{}:{}",
            self.user_prefix,
            instance.platform,
            onebot_user_id.to_string(),
            self.server_name
        );
        let id = OwnedUserId::from_str(&user_id)?;
        id.validate_strict();
        Ok(id)
    }
}

// #[cfg(test)]
// mod test {
//     use reqwest::Url;
//     use ruma::{
//         OwnedDeviceId, ServerName,
//         api::appservice::{Namespace, Namespaces},
//         assign, owned_device_id, owned_server_name, owned_user_id,
//     };
//     use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};
//
//     use crate::service::matrix::MatrixAppService;
//
//     #[tokio::test]
//     async fn test_register() {
//         let console = fmt::Layer::new().with_writer(std::io::stdout).pretty();
//         tracing_subscriber::registry()
//             .with(console)
//             .with(EnvFilter::from_default_env())
//             .init();
//
//         let namespace = assign!(Namespaces::new(), {
//             users: vec![Namespace::new(false, "@mx_ob_.*".to_string())],
//         });
//
//         let appservice = MatrixAppService::new(
//             "http://matrix.xylonx.dev:8448".parse().unwrap(),
//             owned_server_name!("matrix.xylonx.dev"),
//             "0fe72faf4f59e49d114b150ead39c1ab".to_string(),
//             owned_device_id!("mx_ob_test_device_id"),
//             namespace,
//         )
//         .unwrap();
//
//         let admin = appservice.admin().await.unwrap();
//         let id = admin
//             .create_room(
//                 vec![
//                     owned_user_id!("@admin:matrix.xylonx.dev"),
//                     owned_user_id!("@mx_ob_admin:matrix.xylonx.dev"),
//                 ],
//                 Some("test3".to_string()),
//             )
//             .await
//             .unwrap();
//         println!("{:?}", id);
//         //
//         // let client = MatrixClient::new(
//         //     "http://matrix.xylonx.dev:8448".parse().unwrap(),
//         //     owned_server_name!("matrix.xylonx.dev"),
//         //     "0fe72faf4f59e49d114b150ead39c1ab".to_string(),
//         //     owned_device_id!("mx_ob_test_device_id"),
//         //     namespace,
//         // )
//         // .await
//         // .unwrap();
//         //
//         // let admin = client.get_or_new_admin().await.unwrap();
//         // client.create_room(admin.value(), vec![owned_user_id!("@admin")], Some("test1".to_string()))
//         // let account = admin.account();
//         // println!("{:?}", account);
//     }
// }

use std::path::PathBuf;

use ruma::api::appservice::Namespaces;

#[derive(Debug, serde::Deserialize)]
pub struct Settings {
    pub application: ApplicationSettings,

    pub database: DBSettings,

    pub matrix: MatrixSettings,
}

#[serde_with::serde_as]
#[derive(Debug, serde::Deserialize)]
pub struct ApplicationSettings {
    pub addr: String,

    #[serde_as(as = "serde_with::DurationSeconds<u64>")]
    pub timeout: std::time::Duration,

    pub log_dir: PathBuf,
    pub log_file: PathBuf,
}

#[derive(Debug, serde::Deserialize)]
pub struct DBSettings {
    pub uri: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct MatrixSettings {
    pub homeserver_url: String,
    pub server_name: String,
    pub as_token: String,
    pub hs_token: String,
    pub device_id: String,
    pub sender_localpart: String,
    pub user_prefix: String,
    pub room_alias_prefix: String,
    pub namespaces: Namespaces,
}

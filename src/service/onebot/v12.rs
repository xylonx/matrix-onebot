use anyhow::{Result, bail};
use reqwest::{IntoUrl, Url, header};
use serde::{Deserialize, de::DeserializeOwned};
use tracing::{error, info};

use schema::*;

pub mod schema {
    use reqwest::Url;
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;

    /// Messaage Definition
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type", content = "data", rename_all = "snake_case")]
    pub enum Message {
        Text {
            text: String,
        },

        Mention {
            user_id: String,
        },

        MentionAll,

        Image {
            file_id: String,
        },

        Voice {
            file_id: String,
        },

        Audio {
            file_id: String,
        },

        Video {
            file_id: String,
        },

        File {
            file_id: String,
        },

        Location {
            latitude: f64,
            longitude: f64,
            title: String,
            content: String,
        },

        Reply {
            message_id: String,
            user_id: String,
        },
    }

    /// User Definition
    #[derive(Debug, Clone, Deserialize)]
    pub struct UserInfo {
        user_id: String,
        user_name: String,
        user_displayname: Option<String>,
        user_remark: Option<String>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GroupInfo {
        group_id: String,
        group_name: String,
    }

    /// MessageAction is the body shape when sending HTTP request to onebot
    #[derive(Debug, Clone, Serialize)]
    #[serde(tag = "action", content = "params", rename_all = "snake_case")]
    pub enum Action {
        SendMessage(ActionSendMessage),

        GetSelfInfo,

        GetUserInfo { user_id: String },

        GetFriendList,

        GetGroupInfo { group_id: String },

        GetGroupList,

        GetGroupMemberInfo { group_id: String, user_id: String },

        GetGroupMemberList { group_id: String },

        UploadFile(ActionUploadFile),

        GetFile { file_id: String },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "detail_type", rename_all = "snake_case")]
    pub enum ActionSendMessage {
        Private {
            user_id: String,
            message: Vec<Message>,
        },
        Group {
            group_id: String,
            message: Vec<Message>,
        },
    }

    #[derive(Debug, Clone, Serialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    pub enum ActionUploadFile {
        Url { name: String, url: Url },
        Path { name: String, path: PathBuf },
    }

    /// Event is the received events pushed from onebot to my server
    #[serde_with::serde_as]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct Event {
        id: String,

        #[serde_as(as = "serde_with::TimestampSecondsWithFrac<f64>")]
        time: chrono::DateTime<chrono::Utc>,

        #[serde(flatten)]
        content: EventContent,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type", rename_all = "snake_case")]
    pub enum EventContent {
        Meta(EventMeta),
        Message(EventMessage),
        Notice(EventNotice),
        Request,
    }

    #[serde_with::serde_as]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "detail_type", rename_all = "snake_case")]
    pub enum EventMeta {
        Connect {
            version: ServerVersion,
        },

        Heartbeat {
            #[serde_as(as = "serde_with::DurationMilliSeconds<i64>")]
            interval: chrono::Duration,
        },

        StatusUpdate {
            status: ServerStatus,
        },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ServerVersion {
        #[serde(rename = "impl")]
        server_impl: String,
        version: String,
        onebot_version: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ServerStatus {
        good: bool,
        #[serde(default)]
        bots: Vec<ServerBot>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ServerBot {
        online: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "detail_type", rename_all = "snake_case")]
    pub enum EventNotice {
        // For private
        FriendIncrease {
            user_id: String,
        },

        FriendDecrease {
            user_id: String,
        },

        PrivateMessageDelete {
            user_id: String,
            message_id: String,
        },

        // For group
        GroupMemberInrease {
            group_id: String,
            user_id: String,
            operator_id: String,
        },

        GroupMemberDecrease {
            group_id: String,
            user_id: String,
            operator_id: String,
        },

        GroupMessageDelete {
            message_id: String,
            group_id: String,
            user_id: String,
            operator_id: String,
        },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "detail_type", rename_all = "snake_case")]
    pub enum EventMessage {
        Private {
            message_id: String,

            #[serde(default)]
            alt_message: String,

            user_id: String,

            message: Vec<Message>,
        },

        Group {
            message_id: String,

            #[serde(default)]
            alt_message: String,

            group_id: String,

            user_id: String,

            message: Vec<Message>,
        },
    }
}

pub struct Client {
    endpoint: Url,
    http_client: reqwest::Client,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Response<T> {
    status: String,
    #[serde(rename = "retcode")]
    code: i64,
    data: T,
}

impl Client {
    pub fn new<T: IntoUrl, S: ToString>(endpoint: T, access_token: Option<S>) -> Result<Self> {
        let mut headers = header::HeaderMap::new();
        if let Some(token) = access_token {
            headers.insert(
                header::AUTHORIZATION,
                header::HeaderValue::from_str(&format!("Bearer {}", token.to_string()))?,
            );
        }
        let http_client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(Self {
            endpoint: endpoint.into_url()?,
            http_client,
        })
    }

    pub async fn perform_action<T: DeserializeOwned>(&self, action: Action) -> Result<T> {
        let resp = self
            .http_client
            .post(self.endpoint.clone())
            .json(&action)
            .send()
            .await?
            .json::<Response<T>>()
            .await?;

        match resp.code {
            0 => Ok(resp.data),
            _ => {
                error!(status = resp.status, "Error occurred when perform_action");
                bail!(
                    "Error occurred when performing action: err = {:?}, action = {:?}",
                    resp.status,
                    action
                )
            }
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn send_private_message(
        &self,
        user_id: String,
        message: Vec<Message>,
    ) -> Result<String> {
        #[serde_with::serde_as]
        #[derive(Debug, Clone, Deserialize)]
        struct Data {
            message_id: String,
            #[serde_as(as = "serde_with::TimestampMilliSecondsWithFrac<f64>")]
            time: chrono::DateTime<chrono::Utc>,
        }

        let action = Action::SendMessage(ActionSendMessage::Private { user_id, message });
        let data = self.perform_action::<Data>(action).await?;
        info!(message_id = data.message_id, "Send message to private");
        Ok(data.message_id)
    }

    #[tracing::instrument(skip(self))]
    pub async fn send_group_message(
        &self,
        group_id: String,
        message: Vec<Message>,
    ) -> Result<String> {
        #[serde_with::serde_as]
        #[derive(Debug, Clone, Deserialize)]
        struct Data {
            message_id: String,
            #[serde_as(as = "serde_with::TimestampMilliSecondsWithFrac<f64>")]
            time: chrono::DateTime<chrono::Utc>,
        }

        let action = Action::SendMessage(ActionSendMessage::Group { group_id, message });
        let data = self.perform_action::<Data>(action).await?;
        info!(message_id = data.message_id, "Send message to group");
        Ok(data.message_id)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_self_info(&self) -> Result<UserInfo> {
        Ok(self.perform_action(Action::GetSelfInfo).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_user_info(&self, user_id: String) -> Result<UserInfo> {
        Ok(self.perform_action(Action::GetUserInfo { user_id }).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_friend_list(&self) -> Result<Vec<UserInfo>> {
        Ok(self.perform_action(Action::GetFriendList).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_info(&self, group_id: String) -> Result<GroupInfo> {
        let action = Action::GetGroupInfo { group_id };
        Ok(self.perform_action(action).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_list(&self) -> Result<Vec<GroupInfo>> {
        Ok(self.perform_action(Action::GetGroupList).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_member_info(
        &self,
        group_id: String,
        user_id: String,
    ) -> Result<UserInfo> {
        let action = Action::GetGroupMemberInfo { group_id, user_id };
        Ok(self.perform_action(action).await?)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_member_list(&self, group_id: String) -> Result<Vec<UserInfo>> {
        let action = Action::GetGroupMemberList { group_id };
        Ok(self.perform_action(action).await?)
    }
}

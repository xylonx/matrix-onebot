use reqwest::{IntoUrl, Url, header};
use serde::{Deserialize, de::DeserializeOwned};
use tracing::{error, info};

use schema::*;

use crate::error::{Error, Result};

pub mod schema {
    use reqwest::Url;
    use serde::{Deserialize, Serialize};
    use serde_json::Value;
    use std::path::PathBuf;

    use crate::service::onebot::utils::QQCustomFace;

    /// Messaage Definition
    #[serde_with::serde_as]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "type", content = "data", rename_all = "snake_case")]
    pub enum Message {
        Text {
            text: String,
        },

        // Menstion is noticed as qqid or "all"
        // Here, the fuxxking at id the fxxing at string
        //
        #[serde(rename = "at")]
        Menstion {
            qq: MessageMention,
        },

        Image {
            file: String,
        },

        #[serde(rename = "record")]
        Voice {
            file: String,
        },

        Location {
            #[serde(rename = "lat")]
            latitude: f64,
            #[serde(rename = "lon")]
            longitude: f64,
        },

        Reply {
            #[serde_as(as = "serde_with::DisplayFromStr")]
            #[serde(rename = "id")]
            message_id: i32,
        },

        Face {
            id: QQCustomFace,
        },
    }

    #[serde_with::serde_as]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum MessageMention {
        All,

        #[serde(untagged)]
        UserId(#[serde_as(as = "serde_with::DisplayFromStr")] i64),
    }

    /// User Definition
    #[derive(Debug, Clone, Deserialize)]
    pub struct UserInfo {
        pub user_id: i64,
        pub nickname: String,
        pub user_remark: Option<String>,
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct GroupInfo {
        pub group_id: i64,
        pub group_name: String,
    }

    /// MessageAction is the body shape when sending HTTP request to onebot
    #[derive(Debug, Clone, Serialize)]
    #[serde(untagged, rename_all = "snake_case")]
    pub enum Action {
        SendMessage(ActionSendMessage),

        GetSelfInfo,

        GetUserInfo { user_id: i64 },

        GetFriendList,

        GetGroupInfo { group_id: i64 },

        GetGroupList,

        GetGroupMemberInfo { group_id: i64, user_id: i64 },

        GetGroupMemberList { group_id: i64 },

        UploadFile(ActionUploadFile),

        GetMessage { message_id: i32 },

        GetFile { file_id: String },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(untagged, rename_all = "snake_case")]
    pub enum ActionSendMessage {
        Private {
            user_id: i64,
            message: Vec<Message>,
        },
        Group {
            group_id: i64,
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
        pub self_id: i64,

        #[serde_as(as = "serde_with::TimestampSeconds<i64>")]
        pub time: chrono::NaiveDateTime,

        #[serde(flatten)]
        pub content: EventContent,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "post_type", rename_all = "snake_case")]
    pub enum EventContent {
        #[serde(rename = "meta_event")]
        Meta(EventMeta),
        #[serde(alias = "message_sent")]
        Message(EventMessage),
        Notice(EventNotice),
        Request,
    }

    #[serde_with::serde_as]
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "meta_event_type", rename_all = "snake_case")]
    pub enum EventMeta {
        Heartbeat {
            #[serde_as(as = "serde_with::DurationMilliSeconds<i64>")]
            interval: chrono::Duration,

            status: ServerStatus,
        },
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ServerStatus {
        good: bool,
        online: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "notice_type", rename_all = "snake_case")]
    pub enum EventNotice {
        FriendAdd {
            user_id: i64,
        },

        FriendRecall {
            user_id: i64,
            message_id: i32,
        },

        GroupRecall {
            group_id: i64,
            user_id: i64,
            operator_id: i64,
        },

        GroupDecrease {
            group_id: i64,
            user_id: i64,
            operator_id: i64,
        },

        GroupIncrease {
            group_id: i64,
            user_id: i64,
            operator_id: i64,
        },

        #[serde(untagged)]
        Others(Value),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "message_type", rename_all = "snake_case")]
    pub enum EventMessage {
        Private(EventPrivateMessage),
        Group(EventGroupMessage),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub struct EventPrivateMessage {
        pub message_id: i32,
        #[serde(default)]
        pub raw_message: String,
        pub user_id: i64,
        pub message: Vec<Message>,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub struct EventGroupMessage {
        pub message_id: i32,
        #[serde(default)]
        pub raw_message: String,
        pub group_id: i64,
        pub user_id: i64,
        pub message: Vec<Message>,
    }
}

pub struct Client {
    endpoint: Url,
    http_client: reqwest::Client,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Response<T> {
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

    pub async fn perform_action<T: DeserializeOwned>(&self, url: Url, action: Action) -> Result<T> {
        info!("Send HTTP request to endpoint: {}", url);

        let resp = self
            .http_client
            .post(url)
            .json(&action)
            .send()
            .await?
            .error_for_status()?
            .json::<Response<T>>()
            .await?;

        match resp.code {
            0 => Ok(resp.data),
            _ => {
                error!(resp.code, ?action, "Error occurred when perform_action");
                Err(Error::HttpRequest(format!(
                    "Error occurred when performing action: code = {:?}, action = {:?}",
                    resp.code, action
                )))
            }
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn send_private_message(&self, user_id: i64, message: Vec<Message>) -> Result<i32> {
        #[derive(Debug, Clone, Deserialize)]
        struct Data {
            message_id: i32,
        }

        let endpoint = self.endpoint.clone().join("/send_private_msg")?;
        let action = Action::SendMessage(ActionSendMessage::Private { user_id, message });
        let data = self.perform_action::<Data>(endpoint, action).await?;
        info!(data.message_id, "Send message to private");
        Ok(data.message_id)
    }

    #[tracing::instrument(skip(self))]
    pub async fn send_group_message(&self, group_id: i64, message: Vec<Message>) -> Result<i32> {
        #[derive(Debug, Clone, Deserialize)]
        struct Data {
            message_id: i32,
        }

        let endpoint = self.endpoint.clone().join("/send_group_msg")?;
        let action = Action::SendMessage(ActionSendMessage::Group { group_id, message });
        let data = self.perform_action::<Data>(endpoint, action).await?;
        info!(data.message_id, "Send message to group");
        Ok(data.message_id)
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_self_info(&self) -> Result<UserInfo> {
        let endpoint = self.endpoint.clone().join("/get_login_info")?;
        self.perform_action(endpoint, Action::GetSelfInfo).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_user_info(&self, user_id: i64) -> Result<UserInfo> {
        let endpoint = self.endpoint.clone().join("/get_stranger_info")?;
        let action = Action::GetUserInfo { user_id };
        self.perform_action(endpoint, action).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_friend_list(&self) -> Result<Vec<UserInfo>> {
        let endpoint = self.endpoint.clone().join("/get_friend_list")?;
        self.perform_action(endpoint, Action::GetFriendList).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_info(&self, group_id: i64) -> Result<GroupInfo> {
        let endpoint = self.endpoint.clone().join("/get_group_info")?;
        let action = Action::GetGroupInfo { group_id };
        self.perform_action(endpoint, action).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_list(&self) -> Result<Vec<GroupInfo>> {
        let endpoint = self.endpoint.clone().join("/get_group_list")?;
        self.perform_action(endpoint, Action::GetGroupList).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_member_info(&self, group_id: i64, user_id: i64) -> Result<UserInfo> {
        let endpoint = self.endpoint.clone().join("/get_group_member_info")?;
        let action = Action::GetGroupMemberInfo { group_id, user_id };
        self.perform_action(endpoint, action).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_group_member_list(&self, group_id: i64) -> Result<Vec<UserInfo>> {
        let endpoint = self.endpoint.clone().join("/get_group_member_list")?;
        let action = Action::GetGroupMemberList { group_id };
        self.perform_action(endpoint, action).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn get_message(&self, message_id: i32) -> Result<Vec<Message>> {
        #[derive(Debug, Clone, Deserialize)]
        struct Data {
            message: Vec<Message>,
        }
        let endpoint = self.endpoint.clone().join("/get_msg")?;
        let action = Action::GetMessage { message_id };
        Ok(self.perform_action::<Data>(endpoint, action).await?.message)
    }
}

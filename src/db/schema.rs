use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct Puppet {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub mx_user_id: String,

    pub onebot_platform: String,
    pub onebot_user_id: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Portal {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub mx_room_alias: String,
    pub mx_room_id: String,

    pub onebot_platform: String,
    pub onebot_room_id: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Transaction {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub status: String,

    pub mx_txn_id: String,
    pub mx_txn_room_id: String,

    pub onebot_instance_id: Uuid,
    pub onebot_message_id: String,
}

#[derive(Debug)]
pub struct OnebotInstanceRow {
    pub id: Uuid,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub protocol: String,
    pub platform: String,
    pub action_token: String,
    pub event_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnebotInstance {
    pub id: Uuid,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub protocol: OnebotProtocol,
    pub platform: String,
    pub action_token: String,
    pub event_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnebotProtocol {
    V11,
    V12,
}

impl OnebotProtocol {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V11 => "v11",
            Self::V12 => "v12",
        }
    }
}

impl TryFrom<OnebotInstanceRow> for OnebotInstance {
    type Error = sqlx::Error;

    fn try_from(row: OnebotInstanceRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            protocol: row.protocol.try_into()?,
            platform: row.platform,
            action_token: row.action_token,
            event_token: row.event_token,
        })
    }
}

impl TryFrom<String> for OnebotProtocol {
    type Error = sqlx::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "v11" => Ok(Self::V11),
            "v12" => Ok(Self::V12),
            _ => Err(sqlx::Error::Decode(
                format!("invalid onebot protocol: {}", value).into(),
            )),
        }
    }
}

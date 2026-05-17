use std::str::FromStr;

use ruma::{OwnedRoomAliasId, OwnedRoomId, OwnedUserId};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct PuppetRow {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub mx_user_id: String,

    pub onebot_platform: String,
    pub onebot_user_id: String,
}

#[derive(Debug, Clone)]
pub struct Puppet {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub mx_user_id: OwnedUserId,

    pub onebot_platform: String,
    pub onebot_user_id: String,
}

impl TryFrom<PuppetRow> for Puppet {
    type Error = sqlx::Error;

    fn try_from(value: PuppetRow) -> Result<Self, Self::Error> {
        Ok(Puppet {
            id: value.id,
            created_at: value.created_at,
            updated_at: value.updated_at,
            deleted_at: value.deleted_at,
            mx_user_id: OwnedUserId::from_str(&value.mx_user_id).map_err(|e| {
                sqlx::Error::Decode(
                    format!("Failed to decode mx_user_id: {} {}", value.mx_user_id, e).into(),
                )
            })?,
            onebot_platform: value.onebot_platform,
            onebot_user_id: value.onebot_user_id,
        })
    }
}

#[derive(Debug, Clone)]
pub struct PortalRow {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub mx_room_alias: String,
    pub mx_room_id: String,

    pub onebot_platform: String,
    pub onebot_room_id: String,
    pub onebot_room_type: String,
}

#[derive(Debug, Clone)]
pub struct Portal {
    pub id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub mx_room_alias: OwnedRoomAliasId,
    pub mx_room_id: OwnedRoomId,

    pub onebot_platform: String,
    pub onebot_room_id: String,
    pub onebot_room_type: OnebotRoomType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnebotRoomType {
    Private,
    Group,
}

impl OnebotRoomType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Private => "private",
            Self::Group => "group",
        }
    }
}

impl TryFrom<String> for OnebotRoomType {
    type Error = sqlx::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "private" => Ok(Self::Private),
            "group" => Ok(Self::Group),
            _ => Err(sqlx::Error::Decode(
                format!("unknown onebot room type: {value}").into(),
            )),
        }
    }
}

impl TryInto<Portal> for PortalRow {
    type Error = sqlx::Error;

    fn try_into(self) -> Result<Portal, Self::Error> {
        Ok(Portal {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            deleted_at: self.deleted_at,
            mx_room_alias: OwnedRoomAliasId::from_str(&self.mx_room_alias).map_err(|e| {
                sqlx::Error::Decode(format!("Failed to decode portal room alias: {}", e).into())
            })?,
            mx_room_id: OwnedRoomId::from_str(&self.mx_room_id).map_err(|e| {
                sqlx::Error::Decode(format!("Failed to decode portal room id: {}", e).into())
            })?,
            onebot_platform: self.onebot_platform,
            onebot_room_id: self.onebot_room_id,
            onebot_room_type: self.onebot_room_type.try_into()?,
        })
    }
}

#[derive(Debug, Clone)]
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
    pub owner_id: String,
    pub endpoint: String,
    pub action_token: Option<String>,
    pub event_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnebotInstance {
    pub id: Uuid,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub protocol: OnebotProtocol,
    pub platform: String,
    pub owner_id: OwnedUserId,
    pub endpoint: String,
    pub action_token: Option<String>,
    pub event_token: Option<String>,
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
            owner_id: OwnedUserId::from_str(&row.owner_id)
                .map_err(|e| sqlx::Error::Decode(format!("cannot parse owner id: {e}").into()))?,
            endpoint: row.endpoint,
            action_token: row.action_token.filter(|s| !s.is_empty()),
            event_token: row.event_token.filter(|s| !s.is_empty()),
        })
    }
}

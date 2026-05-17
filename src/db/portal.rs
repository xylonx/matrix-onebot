use ruma::{RoomAliasId, RoomId};

use crate::db::schema::{self, OnebotRoomType};

pub async fn get_portal_by_mx_alias(
    pool: &sqlx::PgPool,
    mx_room_alias: &RoomAliasId,
) -> Result<Option<schema::Portal>, sqlx::Error> {
    sqlx::query_as!(
        schema::PortalRow,
        r#"SELECT * FROM portal WHERE mx_room_alias = $1 AND deleted_at IS NULL"#,
        mx_room_alias.as_str(),
    )
    .fetch_optional(pool)
    .await?
    .map(TryInto::try_into)
    .transpose()
}

pub async fn get_portal_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_platform: &str,
    onebot_id: &str,
) -> Result<Option<schema::Portal>, sqlx::Error> {
    sqlx::query_as!(
        schema::PortalRow,
        r#"SELECT * FROM portal WHERE onebot_platform = $1 AND onebot_room_id = $2 AND deleted_at IS NULL"#,
        onebot_platform,
        onebot_id,
    )
    .fetch_optional(pool)
    .await?
    .map(TryInto::try_into)
    .transpose()
}

pub async fn get_portals(pool: &sqlx::PgPool) -> Result<Vec<schema::Portal>, sqlx::Error> {
    sqlx::query_as!(
        schema::PortalRow,
        r#"SELECT * FROM portal WHERE deleted_at IS NULL"#
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(TryInto::try_into)
    .collect()
}

pub async fn insert_portal(
    pool: &sqlx::PgPool,
    mx_room_id: &RoomId,
    mx_room_alias: &RoomAliasId,
    onebot_platform: &str,
    onebot_id: &str,
    ob_room_type: OnebotRoomType,
) -> Result<schema::Portal, sqlx::Error> {
    sqlx::query_as!(
        schema::PortalRow,
        r#"
        INSERT INTO portal (mx_room_id, mx_room_alias, onebot_platform, onebot_room_id, onebot_room_type)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
        mx_room_id.as_str(),
        mx_room_alias.as_str(),
        onebot_platform,
        onebot_id,
        ob_room_type.as_str(),
    )
    .fetch_one(pool)
    .await?
    .try_into()
}

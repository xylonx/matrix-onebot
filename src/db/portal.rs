use ruma::RoomAliasId;

use crate::db::schema;

pub async fn get_portal_by_mx_alias(
    pool: &sqlx::PgPool,
    mx_room_alias: &RoomAliasId,
) -> Result<Option<schema::Portal>, sqlx::Error> {
    Ok(sqlx::query_as!(
        schema::Portal,
        r#"SELECT * FROM portal WHERE mx_room_alias = $1 AND deleted_at IS NULL"#,
        mx_room_alias.as_str(),
    )
    .fetch_optional(pool)
    .await?)
}

pub async fn get_portal_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_platform: &str,
    onebot_id: &str,
) -> Result<Option<schema::Portal>, sqlx::Error> {
    Ok(sqlx::query_as!(
        schema::Portal,
        r#"SELECT * FROM portal WHERE onebot_platform = $1 AND onebot_room_id = $2 AND deleted_at IS NULL"#,
        onebot_platform,
        onebot_id,
    )
    .fetch_optional(pool)
    .await?)
}

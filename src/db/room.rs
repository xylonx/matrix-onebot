use anyhow::Result;

use crate::db::schema;

pub async fn get_room_by_mxid(pool: &sqlx::PgPool, mxid: String) -> Result<Option<schema::Room>> {
    Ok(sqlx::query_as!(
        schema::Room,
        r#"SELECT * FROM "room" WHERE "mx_room_id" = $1 "#,
        mxid
    )
    .fetch_optional(pool)
    .await?)
}

pub async fn get_room_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_id: String,
) -> Result<Option<schema::Room>> {
    Ok(sqlx::query_as!(
        schema::Room,
        r#"SELECT * FROM "room" WHERE "onebot_room_id" = $1 "#,
        onebot_id
    )
    .fetch_optional(pool)
    .await?)
}

use anyhow::Result;

use crate::db::schema;

pub async fn get_user_by_mxid(pool: &sqlx::PgPool, mxid: String) -> Result<Option<schema::User>> {
    Ok(sqlx::query_as!(
        schema::User,
        r#"SELECT * FROM "user" WHERE "mx_user_id" = $1 "#,
        mxid
    )
    .fetch_optional(pool)
    .await?)
}

pub async fn get_user_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_id: String,
) -> Result<Option<schema::User>> {
    Ok(sqlx::query_as!(
        schema::User,
        r#"SELECT * FROM "user" WHERE "onebot_user_id" = $1 "#,
        onebot_id
    )
    .fetch_optional(pool)
    .await?)
}

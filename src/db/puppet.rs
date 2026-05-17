use ruma::UserId;

use crate::db::schema;

pub async fn get_puppet_by_mx_user_id(
    pool: &sqlx::PgPool,
    mx_user_id: &UserId,
) -> Result<Option<schema::Puppet>, sqlx::Error> {
    sqlx::query_as!(
        schema::PuppetRow,
        r#"SELECT * FROM puppet WHERE mx_user_id = $1 AND deleted_at IS NULL"#,
        mx_user_id.as_str(),
    )
    .fetch_optional(pool)
    .await?
    .map(TryInto::try_into)
    .transpose()
}

pub async fn get_user_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_id: &str,
) -> Result<Option<schema::Puppet>, sqlx::Error> {
    sqlx::query_as!(
        schema::PuppetRow,
        r#"SELECT * FROM puppet WHERE onebot_user_id = $1 AND deleted_at IS NULL"#,
        onebot_id
    )
    .fetch_optional(pool)
    .await?
    .map(TryInto::try_into)
    .transpose()
}

pub async fn insert_puppet(
    pool: &sqlx::PgPool,
    mx_user_id: &UserId,
    onebot_platform: &str,
    onebot_user_id: &str,
) -> Result<schema::Puppet, sqlx::Error> {
    sqlx::query_as!(
        schema::PuppetRow,
        r#"
        INSERT INTO puppet (mx_user_id, onebot_platform, onebot_user_id)
        VALUES ($1, $2, $3)
        RETURNING *
        "#,
        mx_user_id.as_str(),
        onebot_platform,
        onebot_user_id
    )
    .fetch_one(pool)
    .await?
    .try_into()
}

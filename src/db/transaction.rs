use anyhow::Result;

use crate::db::schema;

pub async fn get_transaction_by_mxid(
    pool: &sqlx::PgPool,
    mx_txn_id: String,
) -> Result<Option<schema::Transaction>> {
    Ok(sqlx::query_as!(
        schema::Transaction,
        r#"SELECT * FROM "transaction" WHERE "mx_txn_id" = $1 "#,
        mx_txn_id
    )
    .fetch_optional(pool)
    .await?)
}

pub async fn get_transaction_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_msg_id: String,
) -> Result<Option<schema::Transaction>> {
    Ok(sqlx::query_as!(
        schema::Transaction,
        r#"SELECT * FROM "transaction" WHERE "onebot_message_id" = $1 "#,
        onebot_msg_id
    )
    .fetch_optional(pool)
    .await?)
}

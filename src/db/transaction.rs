use uuid::Uuid;

use crate::db::schema;

pub async fn get_transaction_by_mxid(
    pool: &sqlx::PgPool,
    mx_txn_id: &str,
) -> Result<Option<schema::Transaction>, sqlx::Error> {
    Ok(sqlx::query_as!(
        schema::Transaction,
        r#"SELECT * FROM transaction WHERE mx_txn_id = $1 AND deleted_at IS NULL"#,
        mx_txn_id,
    )
    .fetch_optional(pool)
    .await?)
}

pub async fn get_transaction_by_onebot_id(
    pool: &sqlx::PgPool,
    onebot_instance_id: &Uuid,
    onebot_msg_id: &str,
) -> Result<Option<schema::Transaction>, sqlx::Error> {
    Ok(sqlx::query_as!(
        schema::Transaction,
        r#"SELECT * FROM transaction WHERE onebot_instance_id = $1 AND onebot_message_id = $2 AND deleted_at IS NULL"#,
        onebot_instance_id,
        onebot_msg_id,
    )
    .fetch_optional(pool)
    .await?)
}

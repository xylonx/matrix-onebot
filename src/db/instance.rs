use uuid::Uuid;

use crate::db::schema::{self, OnebotInstance};

pub async fn get_onebot_instance_by_protocol_id(
    pool: &sqlx::PgPool,
    protocol: &schema::OnebotProtocol,
    id: &Uuid,
) -> Result<Option<OnebotInstance>, sqlx::Error> {
    sqlx::query_as!(
        schema::OnebotInstanceRow,
        r#"SELECT * FROM onebot_instance WHERE protocol = $1 AND id = $2 AND deleted_at IS NULL"#,
        protocol.as_str(),
        id,
    )
    .fetch_optional(pool)
    .await?
    .map(TryInto::try_into)
    .transpose()
}

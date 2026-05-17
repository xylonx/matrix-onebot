use std::sync::Arc;

use dashmap::mapref::one::Ref;
use ruma::OwnedUserId;
use tracing::info;

use crate::{
    db::{
        puppet::{get_puppet_by_mx_user_id, insert_puppet},
        schema::OnebotInstance,
    },
    error::Result,
    service::matrix::{MatrixAppService, ghost::Ghost},
};

pub struct PuppetHandler {
    pool: sqlx::PgPool,
    appservice: Arc<MatrixAppService>,
    instance: Arc<OnebotInstance>,
}

impl PuppetHandler {
    pub fn new(
        pool: sqlx::PgPool,
        appservice: Arc<MatrixAppService>,
        instance: Arc<OnebotInstance>,
    ) -> Self {
        Self {
            pool,
            appservice,
            instance,
        }
    }

    pub async fn ensure_ghost(&self, id: &str) -> Result<Ref<'_, OwnedUserId, Ghost>> {
        let mx_id = self.appservice.puppet_mx_user_id(&self.instance, id)?;
        let ghost = self.appservice.new_ghost(&mx_id).await?;
        match get_puppet_by_mx_user_id(&self.pool, &mx_id).await? {
            Some(user) => Ok(ghost),
            None => {
                // User does not exist. Register it first
                ghost.register().await?;
                // Then insert the puppet mapping
                let puppet = insert_puppet(&self.pool, &mx_id, &self.instance.platform, id).await?;
                info!(?puppet, "insert puppet");
                Ok(ghost)
            }
        }
    }
}

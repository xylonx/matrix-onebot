use std::{ops::Deref, sync::Arc};

use crate::service::matrix::MatrixClient;

#[derive(Debug, Clone)]
pub struct AppState(Arc<AppStateInner>);

impl Deref for AppState {
    type Target = AppStateInner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AppState {
    pub fn new(pool: sqlx::PgPool, hs_token: String, matrix_client: MatrixClient) -> Self {
        Self(Arc::new(AppStateInner {
            pool,
            hs_token,
            matrix_client,
        }))
    }
}

#[derive(Debug, Clone)]
pub struct AppStateInner {
    /// Database related fields
    pub pool: sqlx::PgPool,

    /// Matrix client
    pub hs_token: String,
    pub matrix_client: MatrixClient,
    // Onebot 11 related fields
    // pub onebot11_secret: Option<String>,
}

use std::{ops::Deref, sync::Arc};

use axum::{Extension, extract::FromRequestParts};

use crate::{error::Error, service::matrix::MatrixAppService};

#[derive(Debug, Clone)]
pub struct AppState(Arc<AppStateInner>);

impl Deref for AppState {
    type Target = AppStateInner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AppState {
    pub fn new(pool: sqlx::PgPool, hs_token: String, matrix_appservice: MatrixAppService) -> Self {
        Self(Arc::new(AppStateInner {
            pool,
            hs_token,
            matrix_appservice: Arc::new(matrix_appservice),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct AppStateInner {
    /// Database related fields
    pub pool: sqlx::PgPool,

    pub hs_token: String,
    pub matrix_appservice: Arc<MatrixAppService>,
}

#[derive(Debug, FromRequestParts)]
#[from_request(rejection(Error))]
pub struct StateExtractor {
    #[from_request(via(Extension))]
    pub state: AppState,
}

use axum::{Json, http::StatusCode, response::IntoResponse};
use serde_json::json;
use tracing::error;

use crate::error::Error;

impl Error {
    fn status_code(&self) -> StatusCode {
        match self {
            Error::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Error::Sqlx(_) | Error::Extension(_) => StatusCode::INTERNAL_SERVER_ERROR,
            _ => StatusCode::BAD_REQUEST,
        }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        let code = self.status_code();
        let msg = self.to_string();
        error!(%msg, "error response");
        (code, Json(json!({ "error": msg, "message": msg }))).into_response()
    }
}

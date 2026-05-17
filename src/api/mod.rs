mod matrix;
mod onebot;
mod response;
pub mod state;

pub fn router() -> axum::Router {
    axum::Router::new()
        .merge(matrix::router())
        .merge(onebot::router())
}

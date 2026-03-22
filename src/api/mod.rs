pub mod matrix;
pub mod onebot;
pub mod state;

pub fn router(state: state::AppState) -> axum::Router {
    let onebot11_router = onebot::v11::router();
    axum::Router::new().merge(onebot11_router).with_state(state)
}

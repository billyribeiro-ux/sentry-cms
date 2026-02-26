use axum::Router;

pub mod common;
pub mod v0;

pub fn routes() -> Router {
    Router::new().merge(v0::routes())
}

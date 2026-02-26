use axum::{
    routing::{get, post, put},
    Router,
};
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    trace::TraceLayer,
};

use crate::{config::Config, AppState};

pub mod api;

pub struct App {
    pub router: Router,
    pub config: Config,
}

pub async fn build(config: Config) -> anyhow::Result<App> {
    let state = AppState::new(config.clone()).await?;
    let shared_state = Arc::new(state);

    // Build API router
    let api_router = api::v0::routes();

    // Main router with middleware - order matters: middleware layers are applied in reverse
    let router = api_router
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(CorsLayer::permissive()),
        )
        .with_state(shared_state);

    Ok(App { router, config })
}

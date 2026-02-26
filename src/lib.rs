pub mod app;
pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod telemetry;
pub mod utils;

pub mod api {
    pub mod common;
    pub mod v0;
}

pub mod core {
    pub mod event_manager;
    pub mod grouping;
    pub mod search;
}

pub mod services {
    pub mod redis;
}

use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<config::Config>,
    pub db_pool: db::DbPool,
    pub redis: Option<Arc<services::redis::RedisPool>>,
}

impl AppState {
    pub async fn new(config: config::Config) -> anyhow::Result<Self> {
        let db_pool = db::create_pool(&config.database).await?;
        
        let redis = if let Some(redis_config) = &config.redis {
            Some(Arc::new(services::redis::create_pool(redis_config).await?))
        } else {
            None
        };

        Ok(Self {
            config: Arc::new(config),
            db_pool,
            redis,
        })
    }
}

use crate::config::DatabaseConfig;
use crate::error::{AppError, Result};
use sqlx::postgres::{PgPool, PgPoolOptions};

pub type DbPool = PgPool;

pub async fn create_pool(config: &DatabaseConfig) -> Result<DbPool> {
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(std::time::Duration::from_secs(config.acquire_timeout_secs))
        .idle_timeout(std::time::Duration::from_secs(config.idle_timeout_secs))
        .max_lifetime(std::time::Duration::from_secs(config.max_lifetime_secs))
        .connect(&config.url)
        .await
        .map_err(|e| {
            tracing::error!("Failed to connect to database: {}", e);
            AppError::Database(e)
        })?;

    // Verify connection
    sqlx::query("SELECT 1")
        .fetch_one(&pool)
        .await
        .map_err(AppError::Database)?;

    tracing::info!("Database connection pool established");
    Ok(pool)
}

pub mod models;

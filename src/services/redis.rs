use crate::config::RedisConfig;
use redis::aio::ConnectionManager;

pub type RedisPool = ConnectionManager;

pub async fn create_pool(config: &RedisConfig) -> anyhow::Result<RedisPool> {
    let client = redis::Client::open(config.url.clone())?;
    let manager = ConnectionManager::new(client).await?;
    Ok(manager)
}

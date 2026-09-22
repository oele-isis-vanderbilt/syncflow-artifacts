use redis::{AsyncCommands, Client, Commands, JsonAsyncCommands, aio::ConnectionManager};
use redis_macros::Json;
use thiserror::Error;

use crate::common::RedisConfig;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

fn enc(s: &str) -> String {
    utf8_percent_encode(s, NON_ALPHANUMERIC).to_string()
}

fn build_redis_url(cfg: &RedisConfig) -> String {
    // Unix socket takes priority — host/port/tls are irrelevant in this mode.
    if let Some(path) = &cfg.unix_socket {
        let mut url = format!("redis+unix://{}", path);
        // Unix socket URLs carry auth as query params, not userinfo.
        let mut params = vec![];
        if let Some(u) = &cfg.username {
            params.push(format!("username={}", enc(u)));
        }
        if let Some(p) = &cfg.password {
            params.push(format!("password={}", enc(p)));
        }
        if let Some(db) = cfg.db {
            params.push(format!("db={}", db));
        }
        if !params.is_empty() {
            url.push('?');
            url.push_str(&params.join("&"));
        }
        return url;
    }

    let scheme = if cfg.tls { "rediss" } else { "redis" };

    // Build the userinfo segment ("user:pass@", ":pass@", "user@", or nothing).
    let userinfo = match (&cfg.username, &cfg.password) {
        (Some(u), Some(p)) => format!("{}:{}@", enc(u), enc(p)),
        (None, Some(p)) => format!(":{}@", enc(p)), // requirepass-style
        (Some(u), None) => format!("{}@", enc(u)),  // rare: user, no pass
        (None, None) => String::new(),
    };

    let host = if cfg.host.contains(':') && !cfg.host.starts_with('[') {
        format!("[{}]", cfg.host)
    } else {
        cfg.host.clone()
    };

    let path = match cfg.db {
        Some(db) => format!("/{}", db),
        None => "/".to_string(),
    };

    format!(
        "{scheme}://{userinfo}{host}:{port}{path}",
        scheme = scheme,
        userinfo = userinfo,
        host = host,
        port = cfg.port,
        path = path
    )
}

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
}

#[derive(Debug, Clone)]
pub struct RedisClient {
    connection_manager: ConnectionManager,
    config: RedisConfig,
}

impl RedisClient {
    pub async fn new(redis_config: &RedisConfig) -> Result<Self, ClientError> {
        let url = build_redis_url(redis_config);
        let connection = Client::open(url)?;

        let connection_manager = ConnectionManager::new(connection).await?;
        Ok(Self {
            connection_manager,
            config: redis_config.clone(),
        })
    }

    pub async fn put_json_with_zset<T: serde::Serialize + Send + Sync>(
        &mut self,
        zset_key: &str,
        key: &str,
        score: f64,
        value: &T,
        ttl: Option<u64>,
    ) -> Result<(), ClientError> {
        const DEFAULT_TTL: u64 = 3600 * 24; // Default to 24 hours if not specified
        let expiry_seconds = ttl.unwrap_or(self.config.ttl.unwrap_or(DEFAULT_TTL)); // Default to 1 hour if not specified

        let _: () = redis::pipe()
            .json_set(key, "$", value)?
            .expire(key, expiry_seconds as i64)
            .zadd(zset_key, key, score)
            .expire(zset_key, expiry_seconds as i64)
            .ignore()
            .query_async(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;

        Ok(())
    }

    pub async fn get_entries_between<T: serde::de::DeserializeOwned + Send + Sync + 'static>(
        &mut self,
        zset_key: &str,
        start: f64,
        end: f64,
    ) -> Result<Vec<T>, ClientError> {
        let keys: Vec<String> = self
            .connection_manager
            .zrangebyscore(zset_key, start, end)
            .await
            .map_err(ClientError::Redis)?;

        if keys.is_empty() {
            return Ok(Vec::new());
        }

        let mut pipe = redis::pipe();
        for key in &keys {
            pipe.json_get(key, "$");
        }

        let results: Vec<Json<T>> = pipe
            .query_async(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;

        Ok(results.into_iter().map(|Json(v)| v).collect())
    }
}

// Tests for the RedisClient
#[cfg(test)]
mod tests {
    use redis_macros::{FromRedisValue, ToRedisArgs};

    use super::*;
    use crate::common::RedisConfig;

    #[derive(Debug, Clone, ToRedisArgs, serde::Serialize, serde::Deserialize, FromRedisValue)]
    struct TestData {
        id: u32,
        name: String,
        value: f64,
    }

    async fn create_connection() -> Result<RedisClient, ClientError> {
        let config = RedisConfig::build(Some(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/config.test.toml"
            )
            .to_string(),
        ))
        .unwrap();
        Ok(RedisClient::new(&config).await?)
    }

    #[tokio::test]
    async fn test_redis_client_new() -> Result<(), ClientError> {
        let client = create_connection().await?;
        Ok(())
    }

    #[tokio::test]
    async fn test_put_and_get_json_with_zset() -> Result<(), ClientError> {
        let mut client = create_connection().await?;

        let data = (0..10)
            .map(|i| TestData {
                id: i,
                name: format!("Item {}", i),
                value: i as f64 * 10.0,
            })
            .collect::<Vec<_>>();

        for item in &data {
            client
                .put_json_with_zset(
                    "test_zset",
                    &format!("item:{}", item.id),
                    item.value,
                    item,
                    Some(60),
                )
                .await?;
        }

        let items_returned: Vec<TestData> =
            client.get_entries_between("test_zset", 30.0, 81.0).await?;

        assert_eq!(items_returned.len(), 6);

        assert_eq!(items_returned[0].id, 3);
        assert_eq!(items_returned[5].id, 8);

        Ok(())
    }
}

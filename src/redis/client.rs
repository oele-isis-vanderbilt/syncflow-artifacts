use redis::{AsyncCommands, Client, JsonAsyncCommands, aio::ConnectionManager};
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

const DEFAULT_TTL: u64 = 3600 * 24; // Default to 24 hours if not specified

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
    /// Get a mutable reference to the connection manager.
    /// Used by stream operations that need direct Redis command access.
    pub fn connection(&mut self) -> &mut ConnectionManager {
        &mut self.connection_manager
    }

    pub async fn new_from_config(redis_config: &RedisConfig) -> Result<Self, ClientError> {
        Self::new_from_config_with_timeout(redis_config, None).await
    }

    /// Create a new Redis client with a custom response timeout.
    /// Use this for connections that will perform blocking operations (e.g., XREADGROUP BLOCK).
    pub async fn new_from_config_with_timeout(
        redis_config: &RedisConfig,
        response_timeout: Option<std::time::Duration>,
    ) -> Result<Self, ClientError> {
        let url = build_redis_url(redis_config);
        println!("Connecting to Redis at: {}", url);
        let client = Client::open(url)?;
        tracing::debug!(host = %redis_config.host, port = redis_config.port, tls = redis_config.tls, "connecting to Redis");

        // Configure connection manager with custom timeout for blocking operations
        let connection_manager = if let Some(timeout) = response_timeout {
            use redis::aio::ConnectionManagerConfig;
            let config = ConnectionManagerConfig::new().set_response_timeout(Some(timeout));
            ConnectionManager::new_with_config(client, config).await?
        } else {
            ConnectionManager::new(client).await?
        };

        tracing::info!(
            host = %redis_config.host, port = redis_config.port, tls = redis_config.tls,
            response_timeout = ?response_timeout,
            "connected to Redis"
        );
        Ok(Self {
            connection_manager,
            config: redis_config.clone(),
        })
    }

    pub async fn put_json(
        &mut self,
        key: &str,
        value: &(impl serde::Serialize + Send + Sync),
    ) -> Result<(), ClientError> {
        let ttl = self.config.ttl.unwrap_or(DEFAULT_TTL) as i64; // default 24h

        let mut pipe = redis::pipe();
        pipe.atomic()
            .json_set(key, "$", value)
            .map_err(ClientError::Redis)?
            .ignore()
            .expire(key, ttl)
            .ignore();

        pipe.query_async::<()>(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;

        Ok(())
    }

    pub async fn get_json<T: serde::de::DeserializeOwned + Send + Sync + 'static>(
        &mut self,
        key: &str,
    ) -> Result<Option<T>, ClientError> {
        let result: Option<Json<T>> = self
            .connection_manager
            .json_get(key, "$")
            .await
            .map_err(ClientError::Redis)?;

        Ok(result.map(|Json(v)| v))
    }

    /// Sets a JSON value in Redis and adds the key to a sorted set with the given score.
    /// Optionally sets a TTL for both the key and the sorted set.
    pub async fn put_json_with_zset<T: serde::Serialize + Send + Sync>(
        &mut self,
        zset_key: &str,
        key: &str,
        score: f64,
        value: &T,
        ttl: Option<u64>,
    ) -> Result<(), ClientError> {
        let expiry_seconds = ttl.unwrap_or(self.config.ttl.unwrap_or(DEFAULT_TTL)); // Default to 1 hour if not specified

        let _: () = redis::pipe()
            .atomic()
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

    /// Updates a JSON value in Redis using a closure.
    /// Returns `true` if the key existed and was updated, `false` if the key was not found.
    pub async fn update_json<T>(
        &mut self,
        key: &str,
        updater: impl FnOnce(&mut T),
    ) -> Result<bool, ClientError>
    where
        T: serde::de::DeserializeOwned + serde::Serialize + Send + Sync + 'static,
    {
        let value: Option<Json<T>> = self
            .connection_manager
            .json_get(key, "$")
            .await
            .map_err(ClientError::Redis)?;

        match value {
            Some(Json(mut data)) => {
                updater(&mut data);
                self.connection_manager
                    .json_set::<_, _, _, ()>(key, "$", &data)
                    .await
                    .map_err(ClientError::Redis)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Adds a member to a sorted set with a score.
    pub async fn add_to_zset(
        &mut self,
        zset_key: &str,
        member: &str,
        score: f64,
        ttl: Option<u64>,
    ) -> Result<(), ClientError> {
        let expiry_seconds = ttl.unwrap_or(self.config.ttl.unwrap_or(DEFAULT_TTL));

        let mut pipe = redis::pipe();
        pipe.atomic()
            .zadd(zset_key, member, score)
            .ignore()
            .expire(zset_key, expiry_seconds as i64)
            .ignore();

        pipe.query_async::<()>(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;

        Ok(())
    }

    /// Removes a member from a sorted set.
    pub async fn remove_from_zset(
        &mut self,
        zset_key: &str,
        member: &str,
    ) -> Result<(), ClientError> {
        self.connection_manager
            .zrem::<_, _, ()>(zset_key, member)
            .await
            .map_err(ClientError::Redis)?;
        Ok(())
    }

    pub async fn get_json_by_zset<T>(&mut self, zset_key: &str) -> Result<Vec<T>, ClientError>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static,
    {
        let keys: Vec<String> = self
            .connection_manager
            .zrange(zset_key, 0, -1)
            .await
            .map_err(ClientError::Redis)?;

        if keys.is_empty() {
            return Ok(Vec::new());
        }

        let mut pipe = redis::pipe();
        for key in &keys {
            pipe.json_get(key, "$").map_err(ClientError::Redis)?;
        }

        let results: Vec<Option<Json<T>>> = pipe
            .query_async(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;

        Ok(results
            .into_iter()
            .filter_map(|opt| opt.map(|Json(v)| v))
            .collect())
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
            pipe.json_get(key, "$").map_err(ClientError::Redis)?;
        }

        let results: Vec<Option<Json<T>>> = pipe
            .query_async(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;

        Ok(results
            .into_iter()
            .filter_map(|opt| opt.map(|Json(v)| v))
            .collect())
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
        RedisClient::new_from_config(&config).await
    }

    #[tokio::test]
    async fn test_redis_client_new() -> Result<(), ClientError> {
        let _client = create_connection().await?;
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

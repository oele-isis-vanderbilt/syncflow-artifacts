use redis::streams::{StreamRangeReply, StreamReadOptions, StreamReadReply};
use redis::{AsyncCommands, Client, JsonAsyncCommands, aio::ConnectionManager};
use redis_macros::Json;
use std::collections::HashSet;
use thiserror::Error;

use crate::common::RedisConfig;
use crate::redis::keys;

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

/// Expiry applied to keys written by `put_json_indexed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTtl {
    /// The configured `redis.ttl`, or 24 hours when unset.
    Default,
    /// Expire after this many seconds.
    Seconds(u64),
    /// Never expire (removes any existing expiry). Only for test fixtures and seed data.
    Persist,
}

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    /// A key component would break the key's hash tag (empty, or contains `{`/`}`).
    #[error("Invalid {field} for a Redis key")]
    InvalidKeyComponent { field: &'static str },

    /// Keys written in one transaction don't share a hash tag, so a cluster would reject them.
    #[error("Keys in one transaction must share a hash tag")]
    CrossSlot,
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

    /// The configuration this client connected with.
    pub fn config(&self) -> &RedisConfig {
        &self.config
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

    /// Atomically sets a JSON value and adds its key to a sorted-set index with the given score.
    /// Both keys get the same expiry (see `KeyTtl`). They must share a hash tag,
    /// since cluster mode rejects a `MULTI` across slots; otherwise returns `CrossSlot`.
    pub async fn put_json_indexed<T: serde::Serialize + Send + Sync>(
        &mut self,
        key: &str,
        index_key: &str,
        score: f64,
        value: &T,
        ttl: KeyTtl,
    ) -> Result<(), ClientError> {
        if keys::hash_tag(key).is_none() || keys::hash_tag(key) != keys::hash_tag(index_key) {
            return Err(ClientError::CrossSlot);
        }
        let expiry_seconds = match ttl {
            KeyTtl::Default => Some(self.config.ttl.unwrap_or(DEFAULT_TTL) as i64),
            KeyTtl::Seconds(seconds) => Some(seconds as i64),
            KeyTtl::Persist => None,
        };

        let mut pipe = redis::pipe();
        pipe.atomic()
            .json_set(key, "$", value)?
            .ignore()
            .zadd(index_key, key, score)
            .ignore();
        for k in [key, index_key] {
            match expiry_seconds {
                Some(seconds) => pipe.expire(k, seconds).ignore(),
                // JSON.SET and ZADD keep an existing expiry, so clear it explicitly.
                None => pipe.persist(k).ignore(),
            };
        }

        pipe.query_async::<()>(&mut self.connection_manager)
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

    /// Returns up to `limit` members of a sorted set, highest score first.
    pub async fn zset_members_rev(
        &mut self,
        zset_key: &str,
        limit: usize,
    ) -> Result<Vec<String>, ClientError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let stop = isize::try_from(limit - 1).unwrap_or(isize::MAX);
        self.connection_manager
            .zrevrange(zset_key, 0, stop)
            .await
            .map_err(ClientError::Redis)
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

    /// Removes every member of a sorted-set index not in `keep`, deleting the member keys too;
    /// returns how many were removed. Members must share the index's hash tag (one slot).
    pub async fn prune_index(
        &mut self,
        index_key: &str,
        keep: &HashSet<String>,
    ) -> Result<usize, ClientError> {
        let members: Vec<String> = self.connection_manager.zrange(index_key, 0, -1).await?;
        let stale: Vec<&String> = members.iter().filter(|m| !keep.contains(*m)).collect();
        if stale.is_empty() {
            return Ok(0);
        }
        let tag = keys::hash_tag(index_key);
        if tag.is_none() || stale.iter().any(|m| keys::hash_tag(m) != tag) {
            return Err(ClientError::CrossSlot);
        }

        let mut pipe = redis::pipe();
        pipe.atomic();
        for member in &stale {
            pipe.del(*member).ignore().zrem(index_key, *member).ignore();
        }
        pipe.query_async::<()>(&mut self.connection_manager).await?;

        Ok(stale.len())
    }

    /// Returns the JSON values indexed in `zset_key` with scores in `[start, end]`.
    pub async fn get_entries_between<T: serde::de::DeserializeOwned + Send + Sync + 'static>(
        &mut self,
        zset_key: &str,
        start: f64,
        end: f64,
    ) -> Result<Vec<T>, ClientError> {
        Ok(self
            .get_entries_between_with_keys(zset_key, start, end)
            .await?
            .into_iter()
            .map(|(_, value)| value)
            .collect())
    }

    /// Like `get_entries_between`, paired with each value's key; keys whose value is gone are skipped.
    pub async fn get_entries_between_with_keys<T>(
        &mut self,
        zset_key: &str,
        start: f64,
        end: f64,
    ) -> Result<Vec<(String, T)>, ClientError>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static,
    {
        let keys: Vec<String> = self
            .connection_manager
            .zrangebyscore(zset_key, start, end)
            .await
            .map_err(ClientError::Redis)?;
        let values = self.get_json_many::<T>(&keys).await?;
        Ok(keys
            .into_iter()
            .zip(values)
            .filter_map(|(key, value)| value.map(|v| (key, v)))
            .collect())
    }

    /// Reads several JSON values in one pipeline, in order; `None` where a key is missing.
    /// The keys should share a hash tag, so a cluster serves them from one slot.
    pub async fn get_json_many<T>(&mut self, keys: &[String]) -> Result<Vec<Option<T>>, ClientError>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static,
    {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut pipe = redis::pipe();
        for key in keys {
            pipe.json_get(key, "$").map_err(ClientError::Redis)?;
        }
        let results: Vec<Option<Json<T>>> = pipe
            .query_async(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;
        Ok(results.into_iter().map(|v| v.map(|Json(v)| v)).collect())
    }

    /// Appends `field = value` to a stream capped at about `maxlen` entries and refreshes
    /// its expiry; returns the new entry's ID.
    pub async fn xadd_capped(
        &mut self,
        key: &str,
        maxlen: usize,
        ttl_seconds: u64,
        field: &str,
        value: &str,
    ) -> Result<String, ClientError> {
        let mut pipe = redis::pipe();
        pipe.cmd("XADD")
            .arg(key)
            .arg("MAXLEN")
            .arg("~")
            .arg(maxlen)
            .arg("*")
            .arg(field)
            .arg(value)
            .expire(key, ttl_seconds as i64)
            .ignore();
        let (id,): (String,) = pipe
            .query_async(&mut self.connection_manager)
            .await
            .map_err(ClientError::Redis)?;
        Ok(id)
    }

    /// ID of a stream's newest entry, or `None` when the stream is empty or missing.
    pub async fn last_stream_id(&mut self, key: &str) -> Result<Option<String>, ClientError> {
        let reply: StreamRangeReply = self
            .connection_manager
            .xrevrange_count(key, "+", "-", 1)
            .await
            .map_err(ClientError::Redis)?;
        Ok(reply.ids.into_iter().next().map(|entry| entry.id))
    }

    /// Reads up to `count` entries after `after_id`, blocking up to `block_ms` for new ones.
    /// Returns each entry's ID and its `field` value (`None` if absent). Use a connection
    /// made with a response timeout above `block_ms`.
    pub async fn read_stream(
        &mut self,
        key: &str,
        after_id: &str,
        block_ms: u64,
        count: usize,
        field: &str,
    ) -> Result<Vec<(String, Option<String>)>, ClientError> {
        let opts = StreamReadOptions::default()
            .block(block_ms as usize)
            .count(count);
        let reply: Option<StreamReadReply> = self
            .connection_manager
            .xread_options(&[key], &[after_id], &opts)
            .await
            .map_err(ClientError::Redis)?;
        Ok(reply
            .into_iter()
            .flat_map(|reply| reply.keys)
            .flat_map(|stream| stream.ids)
            .map(|entry| {
                let value = entry.get::<String>(field);
                (entry.id, value)
            })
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
    async fn test_put_json_indexed_and_get_entries_between() -> Result<(), ClientError> {
        let mut client = create_connection().await?;
        let tag = format!("{{test:{}}}", uuid::Uuid::new_v4());
        let index_key = format!("{tag}:idx");

        let data = (0..10)
            .map(|i| TestData {
                id: i,
                name: format!("Item {}", i),
                value: i as f64 * 10.0,
            })
            .collect::<Vec<_>>();

        for item in &data {
            client
                .put_json_indexed(
                    &format!("{tag}:item:{}", item.id),
                    &index_key,
                    item.value,
                    item,
                    KeyTtl::Seconds(60),
                )
                .await?;
        }

        let items_returned: Vec<TestData> =
            client.get_entries_between(&index_key, 30.0, 81.0).await?;

        assert_eq!(items_returned.len(), 6);

        assert_eq!(items_returned[0].id, 3);
        assert_eq!(items_returned[5].id, 8);

        Ok(())
    }

    #[tokio::test]
    async fn test_put_json_indexed_rejects_cross_slot_keys() -> Result<(), ClientError> {
        let mut client = create_connection().await?;
        let id = uuid::Uuid::new_v4();
        let item = TestData {
            id: 1,
            name: "Item 1".to_string(),
            value: 1.0,
        };

        // Untagged keys, and keys tagged with different tags, must never reach Redis.
        let cases = [
            (format!("test:{id}:item"), format!("test:{id}:idx")),
            (format!("{{a:{id}}}:item"), format!("{{b:{id}}}:idx")),
        ];
        for (key, index_key) in &cases {
            let result = client
                .put_json_indexed(key, index_key, 1.0, &item, KeyTtl::Seconds(60))
                .await;
            assert!(matches!(result, Err(ClientError::CrossSlot)), "{key}");
            assert!(client.get_json::<TestData>(key).await?.is_none(), "{key}");
        }

        Ok(())
    }

    #[tokio::test]
    async fn test_put_json_indexed_persist_clears_expiry() -> Result<(), ClientError> {
        let mut client = create_connection().await?;
        let tag = format!("{{test:{}}}", uuid::Uuid::new_v4());
        let (key, index_key) = (format!("{tag}:item"), format!("{tag}:idx"));
        let item = TestData {
            id: 1,
            name: "Item 1".to_string(),
            value: 1.0,
        };

        client
            .put_json_indexed(&key, &index_key, 1.0, &item, KeyTtl::Seconds(60))
            .await?;
        // Rewriting with Persist must drop the expiry set by the first write.
        client
            .put_json_indexed(&key, &index_key, 1.0, &item, KeyTtl::Persist)
            .await?;
        for k in [&key, &index_key] {
            let ttl: i64 = client.connection().ttl(k).await?;
            assert_eq!(ttl, -1, "{k}");
        }

        let stale = format!("{tag}:stale");
        client
            .put_json_indexed(&stale, &index_key, 2.0, &item, KeyTtl::Persist)
            .await?;
        let keep = HashSet::from([key.clone()]);
        assert_eq!(client.prune_index(&index_key, &keep).await?, 1);
        assert_eq!(client.prune_index(&index_key, &keep).await?, 0);
        let exists: bool = client.connection().exists(&stale).await?;
        assert!(!exists);
        let members: Vec<String> = client.connection().zrange(&index_key, 0, -1).await?;
        assert_eq!(members, vec![key.clone()]);

        let _: () = client.connection().del(&[&key, &index_key]).await?;
        Ok(())
    }
}

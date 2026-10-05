use redis::streams::{StreamReadOptions, StreamReadReply};
use redis::{AsyncCommands, RedisResult};
use serde::{Deserialize, Serialize};

use crate::common::StreamConfig;
use crate::redis::RedisClient;
use crate::redis::client::ClientError;

pub const DEFAULT_STREAM_KEY: &str = "sessions:stream";
pub const DEFAULT_CONSUMER_GROUP: &str = "stream-workers";

/// Message published to the session stream by the orchestrator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamSessionMessage {
    pub session_id: String,
    pub session_name: String,
    pub published_at: i64,
}

/// Claimed session with Redis Stream metadata.
#[derive(Debug, Clone)]
pub struct ClaimedSession {
    pub message_id: String,
    pub session: StreamSessionMessage,
}

/// Diagnostic info about stream and consumer group state.
#[derive(Debug, Clone)]
pub struct StreamDiagnostics {
    pub stream_key: String,
    pub group_name: String,
    pub stream_length: u64,
    pub group_exists: bool,
    pub last_delivered_id: String,
    pub consumers_count: u64,
    pub group_pending: u64,
}

/// Redis Streams wrapper for session distribution.
///
/// Orchestrators publish sessions via `publish()`.
/// Workers claim sessions via `claim_one()` and acknowledge via `ack()`.
pub struct SessionStream {
    client: RedisClient,
    stream_key: String,
    group_name: String,
    consumer_name: String,
}

impl SessionStream {
    /// Create a new SessionStream.
    ///
    /// - `client`: Redis connection
    /// - `config`: Stream configuration (key, group name, timeouts)
    /// - `consumer_name`: Unique identifier for this consumer (e.g., "worker-abc123")
    pub fn new(client: RedisClient, config: &StreamConfig, consumer_name: String) -> Self {
        Self {
            client,
            stream_key: config.stream_key.clone(),
            group_name: config.consumer_group.clone(),
            consumer_name,
        }
    }

    /// Create consumer group if it doesn't exist.
    ///
    /// Should be called once at worker startup. Safe to call multiple times;
    /// returns Ok if group already exists.
    pub async fn ensure_group(&mut self) -> Result<(), ClientError> {
        // XGROUP CREATE sessions:stream workers 0 MKSTREAM
        // We use "0" to read all messages from the beginning for new consumers
        let result: RedisResult<()> = redis::cmd("XGROUP")
            .arg("CREATE")
            .arg(&self.stream_key)
            .arg(&self.group_name)
            .arg("0")
            .arg("MKSTREAM")
            .query_async(self.client.connection())
            .await;

        match result {
            Ok(_) => {
                tracing::info!(
                    stream = %self.stream_key,
                    group = %self.group_name,
                    "created consumer group"
                );
                Ok(())
            }
            Err(e) => {
                // BUSYGROUP means group already exists - that's fine
                if e.to_string().contains("BUSYGROUP") {
                    tracing::debug!(
                        stream = %self.stream_key,
                        group = %self.group_name,
                        "consumer group already exists"
                    );
                    Ok(())
                } else {
                    Err(ClientError::Redis(e))
                }
            }
        }
    }

    /// Publish a session to the stream.
    ///
    /// Called by orchestrator when a new session arrives via RabbitMQ.
    /// Returns the message ID assigned by Redis.
    pub async fn publish(&mut self, message: &StreamSessionMessage) -> Result<String, ClientError> {
        // XADD sessions:stream * session_id "..." session_name "..." published_at "..."
        let message_id: String = redis::cmd("XADD")
            .arg(&self.stream_key)
            .arg("*") // Auto-generate ID
            .arg("session_id")
            .arg(&message.session_id)
            .arg("session_name")
            .arg(&message.session_name)
            .arg("published_at")
            .arg(message.published_at)
            .query_async(self.client.connection())
            .await
            .map_err(ClientError::Redis)?;

        tracing::debug!(
            stream = %self.stream_key,
            message_id = %message_id,
            session_id = %message.session_id,
            "published session to stream"
        );

        Ok(message_id)
    }

    /// Claim one session from the stream, blocking up to `timeout_ms`.
    ///
    /// Returns `None` if timeout expires with no messages.
    /// Called by workers in their main loop.
    pub async fn claim_one(
        &mut self,
        timeout_ms: u64,
    ) -> Result<Option<ClaimedSession>, ClientError> {
        // XREADGROUP GROUP workers CONSUMER {name} BLOCK {timeout} COUNT 1 STREAMS sessions:stream >
        tracing::debug!(
            stream = %self.stream_key,
            group = %self.group_name,
            consumer = %self.consumer_name,
            timeout_ms = timeout_ms,
            "claiming from stream"
        );

        let opts = StreamReadOptions::default()
            .group(&self.group_name, &self.consumer_name)
            .block(timeout_ms as usize)
            .count(1);

        let reply: StreamReadReply = self
            .client
            .connection()
            .xread_options(&[&self.stream_key], &[">"], &opts)
            .await
            .map_err(ClientError::Redis)?;

        tracing::debug!(
            keys_count = reply.keys.len(),
            "xreadgroup response received"
        );

        // Parse the reply
        for stream_key in reply.keys {
            for entry in stream_key.ids {
                let message_id = entry.id.clone();

                // Extract fields from the stream entry
                let session_id: Option<String> = entry.get("session_id");
                let session_name: Option<String> = entry.get("session_name");
                let published_at: Option<i64> = entry.get("published_at");

                if let (Some(session_id), Some(session_name), Some(published_at)) =
                    (session_id, session_name, published_at)
                {
                    return Ok(Some(ClaimedSession {
                        message_id,
                        session: StreamSessionMessage {
                            session_id,
                            session_name,
                            published_at,
                        },
                    }));
                } else {
                    tracing::warn!(
                        message_id = %message_id,
                        "incomplete session message in stream, skipping"
                    );
                }
            }
        }

        // No messages available (timeout)
        Ok(None)
    }

    /// Acknowledge successful processing of a message.
    ///
    /// Called by workers after completing session processing.
    /// Removes the message from the pending entries list.
    pub async fn ack(&mut self, message_id: &str) -> Result<(), ClientError> {
        // XACK sessions:stream workers {message_id}
        let _: i64 = redis::cmd("XACK")
            .arg(&self.stream_key)
            .arg(&self.group_name)
            .arg(message_id)
            .query_async(self.client.connection())
            .await
            .map_err(ClientError::Redis)?;

        tracing::debug!(
            stream = %self.stream_key,
            message_id = %message_id,
            "acknowledged message"
        );

        Ok(())
    }

    /// Get count of pending (unacknowledged) messages.
    ///
    /// Useful for monitoring and scaling decisions.
    pub async fn pending_count(&mut self) -> Result<u64, ClientError> {
        // XPENDING sessions:stream workers
        // Returns: [total_pending, smallest_id, largest_id, [[consumer, count], ...]]
        let result: redis::Value = redis::cmd("XPENDING")
            .arg(&self.stream_key)
            .arg(&self.group_name)
            .query_async(self.client.connection())
            .await
            .map_err(ClientError::Redis)?;

        // Parse the response - first element is total pending count
        if let redis::Value::Array(arr) = result
            && let Some(redis::Value::Int(count)) = arr.first()
        {
            return Ok(*count as u64);
        }

        Ok(0)
    }

    /// Check if stream is empty.
    pub async fn is_empty(&mut self) -> Result<bool, ClientError> {
        Ok(self.len().await? == 0)
    }

    /// Get diagnostic info about the stream and consumer group.
    /// Returns (stream_length, group_exists, pending_count, last_delivered_id)
    pub async fn diagnostics(&mut self) -> Result<StreamDiagnostics, ClientError> {
        let len = self.len().await.unwrap_or(0);

        // XINFO GROUPS stream_key
        let groups_result: redis::Value = redis::cmd("XINFO")
            .arg("GROUPS")
            .arg(&self.stream_key)
            .query_async(self.client.connection())
            .await
            .unwrap_or(redis::Value::Array(vec![]));

        let mut group_exists = false;
        let mut last_delivered_id = String::new();
        let mut consumers_count = 0;
        let mut group_pending = 0;

        if let redis::Value::Array(groups) = groups_result {
            for group in groups {
                if let redis::Value::Array(fields) = group {
                    let mut name = String::new();
                    let mut i = 0;
                    while i + 1 < fields.len() {
                        let key = match &fields[i] {
                            redis::Value::BulkString(b) => String::from_utf8_lossy(b).to_string(),
                            _ => {
                                i += 2;
                                continue;
                            }
                        };
                        match key.as_str() {
                            "name" => {
                                if let redis::Value::BulkString(b) = &fields[i + 1] {
                                    name = String::from_utf8_lossy(b).to_string();
                                }
                            }
                            "last-delivered-id" => {
                                if let redis::Value::BulkString(b) = &fields[i + 1] {
                                    last_delivered_id = String::from_utf8_lossy(b).to_string();
                                }
                            }
                            "consumers" => {
                                if let redis::Value::Int(n) = &fields[i + 1] {
                                    consumers_count = *n as u64;
                                }
                            }
                            "pending" => {
                                if let redis::Value::Int(n) = &fields[i + 1] {
                                    group_pending = *n as u64;
                                }
                            }
                            _ => {}
                        }
                        i += 2;
                    }
                    if name == self.group_name {
                        group_exists = true;
                    }
                }
            }
        }

        Ok(StreamDiagnostics {
            stream_key: self.stream_key.clone(),
            group_name: self.group_name.clone(),
            stream_length: len,
            group_exists,
            last_delivered_id,
            consumers_count,
            group_pending,
        })
    }

    /// Get stream length (total messages, including processed).
    ///
    /// Useful for monitoring queue depth.
    pub async fn len(&mut self) -> Result<u64, ClientError> {
        // XLEN sessions:stream
        let len: u64 = self
            .client
            .connection()
            .xlen(&self.stream_key)
            .await
            .map_err(ClientError::Redis)?;

        Ok(len)
    }

    /// Reclaim messages that have been pending too long (failure recovery).
    ///
    /// Uses XAUTOCLAIM to atomically transfer stale messages to this consumer.
    /// Should be called periodically by workers or orchestrator.
    ///
    /// - `min_idle_ms`: Only reclaim messages idle longer than this (e.g., 60000 for 1 minute)
    /// - `count`: Maximum number of messages to reclaim
    pub async fn recover_stale(
        &mut self,
        min_idle_ms: u64,
        count: usize,
    ) -> Result<Vec<ClaimedSession>, ClientError> {
        // XAUTOCLAIM sessions:stream workers {consumer} {min_idle} 0-0 COUNT {count}
        let result: redis::Value = redis::cmd("XAUTOCLAIM")
            .arg(&self.stream_key)
            .arg(&self.group_name)
            .arg(&self.consumer_name)
            .arg(min_idle_ms)
            .arg("0-0") // Start from beginning
            .arg("COUNT")
            .arg(count)
            .query_async(self.client.connection())
            .await
            .map_err(ClientError::Redis)?;

        let mut claimed = Vec::new();

        // Parse XAUTOCLAIM response: [next_start_id, [[id, [field, value, ...]], ...], [deleted_ids]]
        let redis::Value::Array(arr) = result else {
            return Ok(claimed);
        };
        if arr.len() < 2 {
            return Ok(claimed);
        }
        let redis::Value::Array(entries) = &arr[1] else {
            return Ok(claimed);
        };

        for entry in entries {
            let redis::Value::Array(entry_arr) = entry else {
                continue;
            };
            if entry_arr.len() < 2 {
                continue;
            }

            // First element is message ID
            let redis::Value::BulkString(bytes) = &entry_arr[0] else {
                continue;
            };
            let message_id = String::from_utf8_lossy(bytes).to_string();

            // Second element is array of field-value pairs
            let redis::Value::Array(fields) = &entry_arr[1] else {
                continue;
            };

            let mut session_id = None;
            let mut session_name = None;
            let mut published_at = None;

            let mut i = 0;
            while i + 1 < fields.len() {
                let key = match &fields[i] {
                    redis::Value::BulkString(b) => String::from_utf8_lossy(b).to_string(),
                    _ => {
                        i += 2;
                        continue;
                    }
                };
                let value = match &fields[i + 1] {
                    redis::Value::BulkString(b) => String::from_utf8_lossy(b).to_string(),
                    _ => {
                        i += 2;
                        continue;
                    }
                };

                match key.as_str() {
                    "session_id" => session_id = Some(value),
                    "session_name" => session_name = Some(value),
                    "published_at" => published_at = value.parse().ok(),
                    _ => {}
                }
                i += 2;
            }

            if let (Some(session_id), Some(session_name), Some(published_at)) =
                (session_id, session_name, published_at)
            {
                claimed.push(ClaimedSession {
                    message_id,
                    session: StreamSessionMessage {
                        session_id,
                        session_name,
                        published_at,
                    },
                });
            }
        }

        if !claimed.is_empty() {
            tracing::info!(
                stream = %self.stream_key,
                count = claimed.len(),
                "recovered stale messages"
            );
        }

        Ok(claimed)
    }

    /// Trim the stream to keep only recent messages.
    ///
    /// Uses XTRIM with MAXLEN to remove old entries.
    /// Should be called periodically to prevent unbounded growth.
    pub async fn trim(&mut self, max_len: u64) -> Result<u64, ClientError> {
        // XTRIM sessions:stream MAXLEN ~ {max_len}
        // The ~ allows approximate trimming for better performance
        let trimmed: u64 = redis::cmd("XTRIM")
            .arg(&self.stream_key)
            .arg("MAXLEN")
            .arg("~")
            .arg(max_len)
            .query_async(self.client.connection())
            .await
            .map_err(ClientError::Redis)?;

        if trimmed > 0 {
            tracing::debug!(
                stream = %self.stream_key,
                trimmed = trimmed,
                max_len = max_len,
                "trimmed stream"
            );
        }

        Ok(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::{RedisConfig, StreamConfig};

    async fn create_test_client() -> Result<RedisClient, ClientError> {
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

    fn test_stream_config() -> StreamConfig {
        StreamConfig {
            stream_key: format!("test:sessions:stream:{}", uuid::Uuid::new_v4()),
            consumer_group: "test-workers".to_string(),
            block_timeout_ms: 1000,
        }
    }

    #[tokio::test]
    async fn test_ensure_group_creates_group() -> Result<(), ClientError> {
        let client = create_test_client().await?;
        let config = test_stream_config();
        let mut stream = SessionStream::new(client, &config, "test-consumer-1".to_string());

        // Should succeed creating new group
        stream.ensure_group().await?;

        // Should succeed again (idempotent)
        stream.ensure_group().await?;

        Ok(())
    }

    #[tokio::test]
    async fn test_publish_and_claim() -> Result<(), ClientError> {
        let client = create_test_client().await?;
        let config = test_stream_config();
        let mut stream = SessionStream::new(client, &config, "test-consumer-2".to_string());

        stream.ensure_group().await?;

        // Publish a session
        let msg = StreamSessionMessage {
            session_id: "test-session-123".to_string(),
            session_name: "Test Session".to_string(),
            published_at: chrono::Utc::now().timestamp_millis(),
        };
        let message_id = stream.publish(&msg).await?;
        assert!(!message_id.is_empty());

        // Claim it
        let claimed = stream.claim_one(1000).await?;
        assert!(claimed.is_some());

        let claimed = claimed.unwrap();
        assert_eq!(claimed.session.session_id, "test-session-123");
        assert_eq!(claimed.session.session_name, "Test Session");

        // Ack it
        stream.ack(&claimed.message_id).await?;

        // No more messages
        let claimed2 = stream.claim_one(100).await?;
        assert!(claimed2.is_none());

        Ok(())
    }

    #[tokio::test]
    async fn test_pending_count() -> Result<(), ClientError> {
        let client = create_test_client().await?;
        let config = test_stream_config();
        let mut stream = SessionStream::new(client, &config, "test-consumer-3".to_string());

        stream.ensure_group().await?;

        // Initially no pending
        let count = stream.pending_count().await?;
        assert_eq!(count, 0);

        // Publish and claim (but don't ack)
        let msg = StreamSessionMessage {
            session_id: "pending-test".to_string(),
            session_name: "Pending Test".to_string(),
            published_at: chrono::Utc::now().timestamp_millis(),
        };
        stream.publish(&msg).await?;
        let claimed = stream.claim_one(1000).await?;
        assert!(claimed.is_some());

        // Now should have 1 pending
        let count = stream.pending_count().await?;
        assert_eq!(count, 1);

        // Ack it
        stream.ack(&claimed.unwrap().message_id).await?;

        // Back to 0
        let count = stream.pending_count().await?;
        assert_eq!(count, 0);

        Ok(())
    }
}

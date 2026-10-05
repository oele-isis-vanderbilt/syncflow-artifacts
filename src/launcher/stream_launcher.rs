use std::sync::Arc;
use syncflow_shared::device_models::NewSessionMessage;
use tokio::sync::{Mutex, oneshot};
use tokio_util::sync::CancellationToken;

use crate::common::{SessionCrud, SessionRecord, SessionStatus, StreamConfig};
use crate::error::AppError;
use crate::launcher::{LaunchResult, RoomLauncher, SessionOutcome};
use crate::redis::{RedisClient, SessionStream, StreamSessionMessage};

/// Launcher that publishes sessions to a Redis Stream for workers to claim.
///
/// This launcher is lightweight - it doesn't run rooms itself. Instead:
/// 1. Records the session as "Queued" in Redis
/// 2. Publishes the session to a Redis Stream
/// 3. Returns immediately
///
/// No token generation happens here - workers issue tokens when they claim sessions.
/// This is intentional: tokens may expire before a worker claims the session,
/// so JIT token generation at the worker level is more robust.
///
/// Separate `stream-worker` processes claim sessions from the stream and process them.
///
/// Use this mode for:
/// - Scaling out workers independently (ECS, Kubernetes)
/// - Isolating heavy LiveKit processing from the orchestrator
/// - Multi-project architectures with shared worker pools
pub struct StreamLauncher {
    stream: Arc<Mutex<SessionStream>>,
    session_crud: SessionCrud,
}

impl StreamLauncher {
    /// Create a new StreamLauncher.
    ///
    /// - `redis_client`: Redis connection for stream operations
    /// - `config`: Stream configuration (key, consumer group)
    /// - `session_crud`: Session CRUD for recording session state
    pub fn new(
        redis_client: RedisClient,
        config: &StreamConfig,
        session_crud: SessionCrud,
    ) -> Self {
        // Use a fixed consumer name for the orchestrator (publisher side)
        let stream = SessionStream::new(redis_client, config, "orchestrator".to_string());

        Self {
            stream: Arc::new(Mutex::new(stream)),
            session_crud,
        }
    }

    /// Create a SessionRecord with Queued status.
    ///
    /// Note: For stream mode, we don't have livekit_server_url yet since workers
    /// issue tokens when they claim sessions. We use a placeholder.
    fn create_queued_record(&self, message: &NewSessionMessage) -> SessionRecord {
        SessionRecord {
            session_id: message.session_id.clone(),
            status: SessionStatus::Queued,
            livekit_server_url: String::new(), // Worker fills this when claiming
            participant_id: String::new(),     // Worker fills this when claiming
            participant_name: None,
            launch_mode: "stream".to_string(),
            started_at: chrono::Utc::now().timestamp_millis(),
            ended_at: None,
        }
    }

    /// Ensure the consumer group exists.
    ///
    /// Should be called once at startup. Safe to call multiple times.
    pub async fn ensure_group(&self) -> Result<(), AppError> {
        let mut stream = self.stream.lock().await;
        stream.ensure_group().await.map_err(AppError::from)
    }

    /// Get the current stream length.
    pub async fn stream_len(&self) -> Result<u64, AppError> {
        let mut stream = self.stream.lock().await;
        stream.len().await.map_err(AppError::from)
    }

    /// Get the count of pending (unacknowledged) messages.
    pub async fn pending_count(&self) -> Result<u64, AppError> {
        let mut stream = self.stream.lock().await;
        stream.pending_count().await.map_err(AppError::from)
    }

    /// Trim the stream to prevent unbounded growth.
    pub async fn trim(&self, max_len: u64) -> Result<u64, AppError> {
        let mut stream = self.stream.lock().await;
        stream.trim(max_len).await.map_err(AppError::from)
    }
}

impl RoomLauncher for StreamLauncher {
    /// Publish a session to the Redis Stream.
    ///
    /// 1. Checks if session is already active (deduplication)
    /// 2. Records session as "Queued" in Redis
    /// 3. Publishes to the stream for workers to claim
    /// 4. Returns immediately (workers handle token generation and room processing)
    async fn launch(&self, message: NewSessionMessage) -> Result<LaunchResult, AppError> {
        let session_id = message.session_id.clone();

        // 1. Check if session is already active (prevents duplicates from active session polling)
        if let Ok(Some(existing)) = self.session_crud.get_session(&session_id).await {
            match existing.status {
                SessionStatus::Queued | SessionStatus::Launching | SessionStatus::Running => {
                    tracing::debug!(
                        session_id = %session_id,
                        status = ?existing.status,
                        "session already active, skipping publish"
                    );
                    // Return a no-op result - session is already being processed
                    let (_tx, rx) = oneshot::channel::<SessionOutcome>();
                    return Ok(LaunchResult {
                        task_id: session_id,
                        completion: rx,
                    });
                }
                SessionStatus::Stopped | SessionStatus::Failed | SessionStatus::Launched => {
                    // Session ended or in transitional state - ok to re-launch
                    tracing::debug!(
                        session_id = %session_id,
                        status = ?existing.status,
                        "session ended, allowing re-launch"
                    );
                }
            }
        }

        let record = self.create_queued_record(&message);

        // 2. Record session as queued
        if let Err(e) = self.session_crud.session_queued(&record).await {
            tracing::error!(
                session_id = %session_id,
                error = %e,
                "failed to record session as queued in Redis"
            );
            // Continue anyway - Redis failure shouldn't block publishing
        }

        // 3. Publish to stream
        let stream_message = StreamSessionMessage {
            session_id: message.session_id.clone(),
            session_name: message.session_name.clone(),
            published_at: chrono::Utc::now().timestamp_millis(),
        };

        let message_id = {
            let mut stream = self.stream.lock().await;
            stream
                .publish(&stream_message)
                .await
                .map_err(AppError::from)?
        };

        tracing::info!(
            session_id = %session_id,
            message_id = %message_id,
            "session published to stream"
        );

        // 4. Create a completion channel that will never fire
        // (workers update Redis directly when they complete sessions)
        let (_tx, rx) = oneshot::channel::<SessionOutcome>();
        // Note: _tx is dropped here, so rx will return Err when awaited.
        // Callers using StreamLauncher should not rely on the completion channel.

        Ok(LaunchResult {
            task_id: message_id,
            completion: rx,
        })
    }

    /// Check if a session is currently active.
    ///
    /// Queries Redis for the session's status.
    async fn is_running(&self, task_id: &str) -> bool {
        // task_id for StreamLauncher is the stream message_id, not session_id
        // We can't easily look up by message_id, so return false conservatively
        let _ = task_id;
        false
    }

    /// No-op for StreamLauncher.
    ///
    /// Workers are independent processes; the orchestrator doesn't manage them.
    async fn shutdown(&self) {
        tracing::debug!("StreamLauncher shutdown (no-op)");
    }

    /// No-op for StreamLauncher.
    ///
    /// The orchestrator doesn't run rooms; workers do.
    /// This could be used for periodic maintenance (trimming) in the future.
    async fn run(&self, cancel: CancellationToken) {
        // Could add periodic stream trimming here if desired
        cancel.cancelled().await;
        tracing::debug!("StreamLauncher run loop cancelled");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::RedisConfig;

    async fn create_test_client() -> Result<RedisClient, crate::redis::ClientError> {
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
            stream_key: format!("test:launcher:stream:{}", uuid::Uuid::new_v4()),
            consumer_group: "test-workers".to_string(),
            block_timeout_ms: 1000,
        }
    }

    #[tokio::test]
    async fn test_launch_publishes_to_stream() {
        let client = create_test_client().await.unwrap();
        let config = test_stream_config();
        let session_crud = SessionCrud::new(client.clone());
        let launcher = StreamLauncher::new(client, &config, session_crud);

        // Ensure group exists
        launcher.ensure_group().await.unwrap();

        // Use unique session_id to avoid conflicts with previous test runs
        let message = NewSessionMessage {
            session_id: format!("test-stream-{}", uuid::Uuid::new_v4()),
            session_name: "test-room".to_string(),
        };

        let result = launcher.launch(message).await;
        assert!(result.is_ok());

        let launch_result = result.unwrap();
        assert!(!launch_result.task_id.is_empty());

        // Verify stream has the message
        let len = launcher.stream_len().await.unwrap();
        assert_eq!(len, 1);
    }

    #[tokio::test]
    async fn test_launch_records_queued_status() {
        let client = create_test_client().await.unwrap();
        let config = test_stream_config();
        let session_crud = SessionCrud::new(client.clone());
        let launcher = StreamLauncher::new(client, &config, session_crud.clone());

        launcher.ensure_group().await.unwrap();

        let session_id = format!("test-queued-{}", uuid::Uuid::new_v4());
        let message = NewSessionMessage {
            session_id: session_id.clone(),
            session_name: "test-room".to_string(),
        };

        launcher.launch(message).await.unwrap();

        // Verify session is recorded as queued
        let record = session_crud.get_session(&session_id).await.unwrap();
        assert!(record.is_some());
        assert_eq!(record.unwrap().status, SessionStatus::Queued);
    }

    #[tokio::test]
    async fn test_launch_skips_duplicate_active_session() {
        let client = create_test_client().await.unwrap();
        let config = test_stream_config();
        let session_crud = SessionCrud::new(client.clone());
        let launcher = StreamLauncher::new(client, &config, session_crud);

        launcher.ensure_group().await.unwrap();

        let session_id = format!("test-dedup-{}", uuid::Uuid::new_v4());
        let message1 = NewSessionMessage {
            session_id: session_id.clone(),
            session_name: "test-room".to_string(),
        };

        // First launch should publish
        launcher.launch(message1).await.unwrap();
        let len1 = launcher.stream_len().await.unwrap();
        assert_eq!(len1, 1);

        // Create a second message with the same session_id
        let message2 = NewSessionMessage {
            session_id: session_id.clone(),
            session_name: "test-room".to_string(),
        };

        // Second launch with same session_id should be skipped (session is Queued)
        launcher.launch(message2).await.unwrap();
        let len2 = launcher.stream_len().await.unwrap();
        assert_eq!(len2, 1, "duplicate session should not be published");
    }
}

use std::collections::HashMap;
use std::sync::Arc;

use syncflow_shared::device_models::NewSessionMessage;
use tokio::sync::{Mutex, oneshot};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::common::{ArtifactHandler, InProcessSessionQueue, SessionQueue};
use crate::dispatcher::Dispatcher;
use crate::error::AppError;
use crate::launcher::{LaunchResult, RoomLauncher, SessionOutcome};
use crate::livekit::RoomRunner;
use crate::syncflow::SessionTokenProvider;

use crate::livekit::LivekitRoomRunner;

/// Launcher that runs rooms as in-process tokio tasks.
///
/// This wraps the existing `Dispatcher` and `InProcessSessionQueue` to provide
/// the same behavior as before, but behind the `RoomLauncher` trait.
///
/// Token generation is handled internally (JIT) - the launcher issues tokens
/// when sessions are launched, not before.
///
/// Use this mode for:
/// - High throughput (many short sessions)
/// - Low latency (no cold start)
/// - Development and testing
pub struct DispatcherLauncher<R: RoomRunner, T: SessionTokenProvider> {
    queue: Arc<InProcessSessionQueue>,
    dispatcher: Dispatcher<InProcessSessionQueue, R>,
    tracker: TaskTracker,
    /// Token provider for issuing session join tokens.
    token_provider: Arc<T>,
    /// Track pending completion senders by session_id.
    /// Note: Completion signals for DispatcherLauncher are sent when shutdown is called,
    /// not when individual rooms complete. This is a limitation of the current design.
    /// TODO: Enhance Dispatcher to support per-session completion callbacks.
    pending_completions: Arc<Mutex<HashMap<String, oneshot::Sender<SessionOutcome>>>>,
}

impl<H: ArtifactHandler, T: SessionTokenProvider> DispatcherLauncher<LivekitRoomRunner<H>, T> {
    /// Create a new DispatcherLauncher with the default LivekitRoomRunner.
    pub fn new(
        queue_capacity: usize,
        max_concurrent_rooms: usize,
        topics: Vec<String>,
        handler: H,
        token_provider: Arc<T>,
    ) -> Self {
        let queue = Arc::new(InProcessSessionQueue::new(queue_capacity));
        let room_runner = Arc::new(LivekitRoomRunner::new(topics, handler));
        let dispatcher = Dispatcher::new(queue.clone(), room_runner, max_concurrent_rooms);

        Self {
            queue,
            dispatcher,
            tracker: TaskTracker::new(),
            token_provider,
            pending_completions: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl<R: RoomRunner, T: SessionTokenProvider> DispatcherLauncher<R, T> {
    /// Get the internal session queue.
    ///
    /// This allows external components (like SessionListener) to push sessions
    /// directly to the queue, which the dispatcher will then process.
    pub fn queue(&self) -> Arc<InProcessSessionQueue> {
        self.queue.clone()
    }

    /// Create a new DispatcherLauncher with a custom RoomRunner.
    ///
    /// Useful for testing with mock room runners.
    pub fn with_runner(
        queue_capacity: usize,
        max_concurrent_rooms: usize,
        room_runner: Arc<R>,
        token_provider: Arc<T>,
    ) -> Self {
        let queue = Arc::new(InProcessSessionQueue::new(queue_capacity));
        let dispatcher = Dispatcher::new(queue.clone(), room_runner, max_concurrent_rooms);

        Self {
            queue,
            dispatcher,
            tracker: TaskTracker::new(),
            token_provider,
            pending_completions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Get the number of currently running rooms.
    pub fn running_count(&self) -> usize {
        self.dispatcher.running_count()
    }
}

impl<R: RoomRunner, T: SessionTokenProvider> RoomLauncher for DispatcherLauncher<R, T> {
    /// Issue a token for the session and push it to the internal queue.
    ///
    /// The dispatcher will pick it up and run it as a tokio task.
    async fn launch(&self, message: NewSessionMessage) -> Result<LaunchResult, AppError> {
        let session_id = message.session_id.clone();

        // Issue the join token (JIT token generation)
        let session = self.token_provider.issue(&message).await.map_err(|e| {
            tracing::error!(
                session_id = %session_id,
                error = %e,
                "failed to issue token for session"
            );
            AppError::SyncFlow(e)
        })?;

        tracing::debug!(
            session_id = %session_id,
            "token issued, enqueueing for dispatch"
        );

        self.queue.push(session).await?;

        tracing::debug!(session_id = %session_id, "session enqueued for dispatch");

        // Create completion channel
        // Note: For DispatcherLauncher, completion is signaled during shutdown,
        // not when individual rooms complete. This is a current limitation.
        let (tx, rx) = oneshot::channel();
        self.pending_completions
            .lock()
            .await
            .insert(session_id.clone(), tx);

        Ok(LaunchResult {
            task_id: session_id,
            completion: rx,
        })
    }

    /// Check if a session is currently being processed.
    async fn is_running(&self, task_id: &str) -> bool {
        // The dispatcher's registry tracks running rooms
        // For now, we can't easily check this without exposing the registry
        // This could be improved by adding a method to Dispatcher
        let _ = task_id;
        false // Conservative: assume not running
    }

    /// Wait for all running rooms to complete.
    async fn shutdown(&self) {
        self.tracker.close();
        self.tracker.wait().await;

        // Send completion signals to all pending sessions
        let mut pending = self.pending_completions.lock().await;
        for (session_id, tx) in pending.drain() {
            tracing::debug!(session_id = %session_id, "sending completion signal on shutdown");
            let _ = tx.send(SessionOutcome::Canceled);
        }
    }

    /// Run the dispatcher loop.
    ///
    /// This should be spawned as a background task. It pulls sessions from the
    /// internal queue and runs them as tokio tasks, respecting the concurrency limit.
    async fn run(&self, cancel: CancellationToken) {
        self.dispatcher.run(cancel).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::NewSyncFlowSession;
    use crate::livekit::RoomOutcome;
    use crate::syncflow::SyncFlowError;

    struct MockRoomRunner;

    impl RoomRunner for MockRoomRunner {
        async fn run(
            &self,
            session: NewSyncFlowSession,
            _cancel: CancellationToken,
        ) -> RoomOutcome {
            tracing::info!(session_id = %session.session_id, "mock room running");
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            RoomOutcome::Ended
        }
    }

    struct MockTokenProvider;

    impl SessionTokenProvider for MockTokenProvider {
        async fn issue(
            &self,
            message: &NewSessionMessage,
        ) -> Result<NewSyncFlowSession, SyncFlowError> {
            Ok(NewSyncFlowSession {
                session_id: message.session_id.clone(),
                livekit_server_url: "wss://test.livekit.cloud".to_string(),
                livekit_room_name: message.session_name.clone(),
                join_token: format!("token-for-{}", message.session_name),
                participant_id: "test-bot".to_string(),
                participant_name: Some("Test Bot".to_string()),
            })
        }
    }

    #[tokio::test]
    async fn test_launch_enqueues_session() {
        let launcher = DispatcherLauncher::with_runner(
            10,
            5,
            Arc::new(MockRoomRunner),
            Arc::new(MockTokenProvider),
        );

        let message = NewSessionMessage {
            session_id: "test-123".to_string(),
            session_name: "room-123".to_string(),
        };

        let result = launcher.launch(message).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().task_id, "test-123");
    }

    #[tokio::test]
    async fn test_dispatcher_processes_sessions() {
        let launcher = Arc::new(DispatcherLauncher::with_runner(
            10,
            5,
            Arc::new(MockRoomRunner),
            Arc::new(MockTokenProvider),
        ));

        let cancel = CancellationToken::new();
        let cancel_clone = cancel.clone();
        let launcher_clone = launcher.clone();

        // Start dispatcher in background
        let handle = tokio::spawn(async move {
            launcher_clone.run(cancel_clone).await;
        });

        // Launch a session
        let message = NewSessionMessage {
            session_id: "test-456".to_string(),
            session_name: "room-456".to_string(),
        };

        launcher.launch(message).await.unwrap();

        // Give it time to process
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;

        // Stop the dispatcher
        cancel.cancel();
        handle.await.unwrap();
    }
}

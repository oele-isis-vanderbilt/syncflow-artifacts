mod dispatcher_launcher;
mod process_launcher;
mod stream_launcher;
mod tracked_launcher;

pub use dispatcher_launcher::DispatcherLauncher;
pub use process_launcher::ProcessLauncher;
pub use stream_launcher::StreamLauncher;
pub use tracked_launcher::TrackedLauncher;

use crate::error::AppError;
use std::future::Future;
use syncflow_shared::device_models::NewSessionMessage;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

/// Outcome of a completed session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionOutcome {
    /// Session ended normally (room disconnected)
    Ended,
    /// Session failed (error during execution)
    Failed,
    /// Session was canceled (shutdown signal)
    Canceled,
}

/// Result of launching a room task.
pub struct LaunchResult {
    /// Unique identifier for the launched task.
    pub task_id: String,
    /// Channel that signals when the session completes.
    /// Receivers should await this to know when the session ends.
    pub completion: oneshot::Receiver<SessionOutcome>,
}

/// Trait for launching room tasks.
///
/// Implementations determine WHERE the room runs:
/// - `DispatcherLauncher`: in-process tokio tasks (current behavior)
/// - `ProcessLauncher`: local subprocess (dev/test)
/// - `StreamLauncher`: publish to Redis Stream for workers
/// - `EcsLauncher`: ECS Fargate tasks (production)
///
/// Each launcher is responsible for:
/// - Issuing join tokens (if needed) - JIT token generation
/// - Recording session state in Redis
/// - Launching or delegating the actual room processing
pub trait RoomLauncher: Send + Sync + 'static {
    /// Launch a room task for the given session message.
    ///
    /// The launcher handles token generation internally:
    /// - `DispatcherLauncher`/`ProcessLauncher`: Issue token, then launch
    /// - `StreamLauncher`: Publish to stream without token (workers issue tokens)
    ///
    /// Returns immediately after the task is launched (does not wait for completion).
    fn launch(
        &self,
        message: NewSessionMessage,
    ) -> impl Future<Output = Result<LaunchResult, AppError>> + Send;

    /// Check if a task is still running.
    fn is_running(&self, task_id: &str) -> impl Future<Output = bool> + Send;

    /// Gracefully shut down all running tasks.
    fn shutdown(&self) -> impl Future<Output = ()> + Send;

    /// Start the launcher's background processing loop (if any).
    ///
    /// For DispatcherLauncher, this runs the dispatcher loop that pulls from the queue.
    /// For other launchers, this may be a no-op or run cleanup/monitoring tasks.
    fn run(&self, cancel: CancellationToken) -> impl Future<Output = ()> + Send;
}

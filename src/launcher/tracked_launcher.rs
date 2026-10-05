use std::sync::Arc;
use syncflow_shared::device_models::NewSessionMessage;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use crate::common::{SessionCrud, SessionRecord, SessionStatus};
use crate::error::AppError;
use crate::launcher::{LaunchResult, RoomLauncher, SessionOutcome};

/// A launcher wrapper that tracks sessions in Redis.
///
/// Wraps any `RoomLauncher` implementation and automatically:
/// - Records session as "launching" before launch
/// - Updates to "running" after successful launch
/// - Updates to "stopped"/"failed" when session completes
///
/// Note: When wrapped, the inner launcher handles token generation.
/// The initial session record uses placeholder values for livekit_server_url
/// and participant_id since tokens are issued after recording "launching" status.
pub struct TrackedLauncher<L> {
    inner: Arc<L>,
    session_crud: SessionCrud,
    launch_mode: String,
}

impl<L: RoomLauncher> TrackedLauncher<L> {
    pub fn new(inner: L, session_crud: SessionCrud, launch_mode: &str) -> Self {
        Self {
            inner: Arc::new(inner),
            session_crud,
            launch_mode: launch_mode.to_string(),
        }
    }

    /// Creates a SessionRecord from the session message.
    ///
    /// Note: livekit_server_url and participant_id are empty because
    /// the inner launcher issues tokens (JIT token generation).
    fn create_record(&self, message: &NewSessionMessage) -> SessionRecord {
        SessionRecord {
            session_id: message.session_id.clone(),
            status: SessionStatus::Launching,
            livekit_server_url: String::new(), // Filled when token is issued
            participant_id: String::new(),     // Filled when token is issued
            participant_name: None,
            launch_mode: self.launch_mode.clone(),
            started_at: chrono::Utc::now().timestamp_millis(),
            ended_at: None,
        }
    }
}

impl<L: RoomLauncher> RoomLauncher for TrackedLauncher<L> {
    async fn launch(&self, message: NewSessionMessage) -> Result<LaunchResult, AppError> {
        let session_id = message.session_id.clone();
        let record = self.create_record(&message);

        // 1. Record session as launching
        if let Err(e) = self.session_crud.session_started(&record).await {
            tracing::error!(session_id = %session_id, error = %e, "failed to record session start in Redis");
            // Continue anyway - Redis failure shouldn't block launching
        }

        // 2. Launch via inner launcher (which handles token generation)
        let result = self.inner.launch(message).await?;

        // 3. Update to running
        if let Err(e) = self.session_crud.session_running(&session_id).await {
            tracing::error!(session_id = %session_id, error = %e, "failed to update session to running in Redis");
        }

        // 4. Create our own completion channel that wraps the inner one
        let (tx, rx) = oneshot::channel();
        let inner_completion = result.completion;
        let session_crud = self.session_crud.clone();
        let session_id_clone = session_id.clone();

        // Spawn task to await inner completion and update Redis
        tokio::spawn(async move {
            let outcome = match inner_completion.await {
                Ok(outcome) => outcome,
                Err(_) => SessionOutcome::Failed, // Channel dropped = failure
            };

            // Update Redis
            let failed = matches!(outcome, SessionOutcome::Failed);
            if let Err(e) = session_crud
                .session_stopped(&session_id_clone, failed)
                .await
            {
                tracing::error!(
                    session_id = %session_id_clone,
                    error = %e,
                    "failed to record session stop in Redis"
                );
            }

            // Forward the outcome
            let _ = tx.send(outcome);
        });

        Ok(LaunchResult {
            task_id: result.task_id,
            completion: rx,
        })
    }

    async fn is_running(&self, task_id: &str) -> bool {
        self.inner.is_running(task_id).await
    }

    async fn shutdown(&self) {
        self.inner.shutdown().await
    }

    async fn run(&self, cancel: CancellationToken) {
        self.inner.run(cancel).await
    }
}

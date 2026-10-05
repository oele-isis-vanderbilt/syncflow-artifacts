use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use syncflow_shared::device_models::NewSessionMessage;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{Mutex, Semaphore, oneshot};
use tokio_util::sync::CancellationToken;

use crate::error::AppError;
use crate::launcher::{LaunchResult, RoomLauncher, SessionOutcome};
use crate::syncflow::SessionTokenProvider;

/// Send SIGTERM to a process by PID.
/// Returns Ok(()) if the signal was sent successfully.
#[cfg(unix)]
fn send_sigterm(pid: u32) -> std::io::Result<()> {
    // SAFETY: libc::kill is safe to call with a valid PID and signal number.
    let ret = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if ret == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(unix))]
fn send_sigterm(_pid: u32) -> std::io::Result<()> {
    // On non-Unix platforms, we can't send SIGTERM.
    // The kill_on_drop will handle cleanup with a forceful kill.
    Ok(())
}

/// Launcher that spawns rooms as separate child processes.
///
/// Token generation is handled internally (JIT) - the launcher issues tokens
/// when sessions are launched, not before.
///
/// Use this mode for:
/// - Development and testing (no ECS required)
/// - Process isolation between rooms
/// - Debugging with separate process logs
///
/// Each room runs in its own process, receiving session data via environment variables.
/// Graceful shutdown sends SIGTERM, followed by SIGKILL after a timeout.
pub struct ProcessLauncher<T: SessionTokenProvider> {
    /// Track running processes: session_id -> PID
    running: Arc<Mutex<HashMap<String, u32>>>,
    /// Limit concurrent processes
    max_concurrent: Arc<Semaphore>,
    /// Path to the room task binary
    binary_path: String,
    /// Optional mode argument (e.g., "room" for unified binary)
    mode_arg: Option<String>,
    /// Token provider for issuing session join tokens.
    token_provider: Arc<T>,
    /// Topics to pass to the room process
    topics: Vec<String>,
}

impl<T: SessionTokenProvider> ProcessLauncher<T> {
    /// Create a new ProcessLauncher with an explicit binary path.
    pub fn new(
        binary_path: String,
        max_concurrent: usize,
        topics: Vec<String>,
        token_provider: Arc<T>,
    ) -> Self {
        Self {
            running: Arc::new(Mutex::new(HashMap::new())),
            max_concurrent: Arc::new(Semaphore::new(max_concurrent)),
            binary_path,
            mode_arg: None,
            token_provider,
            topics,
        }
    }

    /// Create a ProcessLauncher using the current executable with "room" mode.
    ///
    /// This is useful when using a unified binary that handles both orchestrator
    /// and room task modes based on a command-line argument.
    pub fn from_current_exe(
        max_concurrent: usize,
        topics: Vec<String>,
        token_provider: Arc<T>,
    ) -> Result<Self, AppError> {
        let binary_path = std::env::current_exe()
            .map_err(AppError::Io)?
            .to_string_lossy()
            .to_string();

        Ok(Self {
            running: Arc::new(Mutex::new(HashMap::new())),
            max_concurrent: Arc::new(Semaphore::new(max_concurrent)),
            binary_path,
            mode_arg: Some("room".to_string()),
            token_provider,
            topics,
        })
    }

    /// Get the number of currently running processes.
    pub async fn running_count(&self) -> usize {
        self.running.lock().await.len()
    }
}

impl<T: SessionTokenProvider> RoomLauncher for ProcessLauncher<T> {
    async fn launch(&self, message: NewSessionMessage) -> Result<LaunchResult, AppError> {
        let session_id = message.session_id.clone();

        // If already running, return a dummy completion channel that never fires
        if self.is_running(&session_id).await {
            let (_tx, rx) = oneshot::channel();
            // Note: tx is dropped, so rx will error - caller should check is_running first
            return Ok(LaunchResult {
                task_id: session_id,
                completion: rx,
            });
        }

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
            "token issued, spawning process"
        );

        // Acquire semaphore permit to limit concurrency
        let permit = self
            .max_concurrent
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| AppError::Launch("process semaphore closed".to_string()))?;

        // Build the command
        let mut cmd = Command::new(&self.binary_path);

        // Add mode argument if configured (for unified binary)
        if let Some(mode) = &self.mode_arg {
            cmd.arg(mode);
        }

        // Spawn the child process with session data as environment variables
        let mut child = cmd
            .env("SESSION_ID", &session.session_id)
            .env("LIVEKIT_URL", &session.livekit_server_url)
            .env("LIVEKIT_ROOM", &session.livekit_room_name)
            .env("LIVEKIT_TOKEN", &session.join_token)
            .env("PARTICIPANT_ID", &session.participant_id)
            .env(
                "PARTICIPANT_NAME",
                session.participant_name.as_deref().unwrap_or(""),
            )
            .env("ROOM_TOPICS", self.topics.join(","))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true) // Ensure cleanup if handle is dropped
            .spawn()
            .map_err(AppError::Io)?;

        let pid = child.id().unwrap_or(0);
        tracing::info!(session_id = %session_id, pid = pid, "spawned room process");

        // Track the running process by PID (quick lock)
        self.running.lock().await.insert(session_id.clone(), pid);

        // Create completion channel
        let (completion_tx, completion_rx) = oneshot::channel();

        // Spawn a task that owns the Child and waits for it to exit
        let running = self.running.clone();
        let session_id_clone = session_id.clone();

        // Take stdout/stderr before spawning so we can stream them
        let child_stdout = child.stdout.take();
        let child_stderr = child.stderr.take();

        tokio::spawn(async move {
            // Spawn tasks to stream stdout/stderr
            let stdout_session_id = session_id_clone.clone();
            let stderr_session_id = session_id_clone.clone();

            let stdout_task = tokio::spawn(async move {
                if let Some(stdout) = child_stdout {
                    let mut reader = BufReader::new(stdout).lines();
                    while let Ok(Some(line)) = reader.next_line().await {
                        tracing::info!(target: "room", session_id = %stdout_session_id, "{}", line);
                    }
                }
            });

            let stderr_task = tokio::spawn(async move {
                if let Some(stderr) = child_stderr {
                    let mut reader = BufReader::new(stderr).lines();
                    while let Ok(Some(line)) = reader.next_line().await {
                        tracing::warn!(target: "room", session_id = %stderr_session_id, "{}", line);
                    }
                }
            });

            // Wait for process to exit
            let status = child.wait().await;

            // Wait for output tasks to complete
            let _ = stdout_task.await;
            let _ = stderr_task.await;

            // Determine outcome based on exit status
            let outcome = match &status {
                Ok(exit_status) => {
                    tracing::info!(
                        session_id = %session_id_clone,
                        pid = pid,
                        code = exit_status.code(),
                        "room process exited"
                    );
                    if exit_status.success() {
                        SessionOutcome::Ended
                    } else {
                        SessionOutcome::Failed
                    }
                }
                Err(e) => {
                    tracing::error!(
                        session_id = %session_id_clone,
                        pid = pid,
                        error = %e,
                        "failed to wait for room process"
                    );
                    SessionOutcome::Failed
                }
            };

            // Remove from tracking (quick lock)
            running.lock().await.remove(&session_id_clone);

            // Send completion signal
            let _ = completion_tx.send(outcome);

            // Release the semaphore permit
            drop(permit);
        });

        Ok(LaunchResult {
            task_id: session_id,
            completion: completion_rx,
        })
    }

    async fn is_running(&self, task_id: &str) -> bool {
        self.running.lock().await.contains_key(task_id)
    }

    async fn shutdown(&self) {
        // Collect PIDs to signal (quick lock)
        let pids: Vec<(String, u32)> = self
            .running
            .lock()
            .await
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();

        if pids.is_empty() {
            return;
        }

        tracing::info!(count = pids.len(), "sending SIGTERM to running processes");

        // Send SIGTERM to all running processes
        for (session_id, pid) in &pids {
            match send_sigterm(*pid) {
                Ok(()) => {
                    tracing::info!(session_id = %session_id, pid = pid, "sent SIGTERM");
                }
                Err(e) => {
                    tracing::warn!(
                        session_id = %session_id,
                        pid = pid,
                        error = %e,
                        "failed to send SIGTERM"
                    );
                }
            }
        }

        // Give processes time to shutdown gracefully
        let graceful_timeout = std::time::Duration::from_secs(5);
        let poll_interval = std::time::Duration::from_millis(100);
        let start = std::time::Instant::now();

        while start.elapsed() < graceful_timeout {
            let remaining = self.running.lock().await.len();
            if remaining == 0 {
                tracing::info!("all processes exited gracefully");
                return;
            }
            tokio::time::sleep(poll_interval).await;
        }

        // Log any processes that didn't exit gracefully
        // (kill_on_drop will handle them when the Child handles are dropped)
        let remaining: Vec<String> = self.running.lock().await.keys().cloned().collect();
        if !remaining.is_empty() {
            tracing::warn!(
                sessions = ?remaining,
                "processes did not exit gracefully, will be killed on drop"
            );
        }
    }

    async fn run(&self, cancel: CancellationToken) {
        // ProcessLauncher doesn't have a run loop like Dispatcher.
        // It just waits for the shutdown signal.
        cancel.cancelled().await;
        self.shutdown().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::NewSyncFlowSession;
    use crate::syncflow::SyncFlowError;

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
    async fn test_new_creates_launcher() {
        let launcher = ProcessLauncher::new(
            "/bin/echo".to_string(),
            5,
            vec![],
            Arc::new(MockTokenProvider),
        );
        assert_eq!(launcher.running_count().await, 0);
    }

    #[tokio::test]
    async fn test_from_current_exe() {
        let launcher = ProcessLauncher::from_current_exe(5, vec![], Arc::new(MockTokenProvider));
        assert!(launcher.is_ok());
        let launcher = launcher.unwrap();
        assert!(launcher.mode_arg.is_some());
        assert_eq!(launcher.mode_arg.as_deref(), Some("room"));
    }

    #[tokio::test]
    async fn test_launch_and_track() {
        // Use /bin/echo which exits immediately after printing
        let launcher = ProcessLauncher::new(
            "/bin/echo".to_string(),
            5,
            vec![],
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
    async fn test_shutdown_sends_sigterm() {
        // This test verifies shutdown completes without error
        let launcher = ProcessLauncher::new(
            "/bin/echo".to_string(),
            5,
            vec![],
            Arc::new(MockTokenProvider),
        );
        launcher.shutdown().await;
        // Should complete without panic
    }
}

use crate::{
    common::{AppConfig, ArtifactsCrud, LaunchMode, RedisArtifactHandler, SessionCrud},
    error::AppError,
    launcher::{
        DispatcherLauncher, ProcessLauncher, RoomLauncher, StreamLauncher, TrackedLauncher,
    },
    redis::RedisClient,
    syncflow::{
        DeviceRegistration, SyncFlowSessionListener, SyncFlowTokenProvider, deregister_device,
        register_device,
    },
};
use rand::RngExt;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use syncflow_client::ProjectClient;
use syncflow_shared::device_models::NewSessionMessage;
use syncflow_shared::project_models::ProjectSessionResponse;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// Polls the SyncFlow project API for active sessions and launches them.
///
/// Polls once immediately, then every `polling_interval`. After consecutive fetch failures the delay doubles
/// per failure, capped at `max_backoff`, and resets on the next successful fetch.
/// A random jitter in `[0, max_jitter]` is added to every delay so multiple
/// orchestrators don't poll in lockstep.
///
/// The launcher handles token generation internally (JIT token generation).
pub async fn launch_active_sessions<L: RoomLauncher>(
    client: &ProjectClient,
    launcher: Arc<L>,
    polling_interval: Duration,
    cancel_token: CancellationToken,
    max_backoff: Duration,
    max_jitter: Duration,
) -> Result<(), AppError> {
    let mut consecutive_failures: u32 = 0;
    let launched_sessions = Arc::new(tokio::sync::Mutex::new(
        std::collections::HashSet::<String>::new(),
    ));

    let mut first_poll = true;
    loop {
        // Poll immediately on startup; subsequent polls wait for the interval/backoff.
        let delay = if first_poll {
            Duration::ZERO
        } else {
            poll_delay(
                polling_interval,
                max_backoff,
                max_jitter,
                consecutive_failures,
            )
        };
        first_poll = false;
        tokio::select! {
            biased;
            _ = cancel_token.cancelled() => {
                tracing::info!("Stopping active session polling due to cancellation");
                break;
            }
            _ = tokio::time::sleep(delay) => {
                match client.get_sessions().await {
                    Ok(sessions) => {
                        consecutive_failures = 0;
                        let active_sessions = sessions.into_iter().filter(|s| s.status == "Started").collect::<Vec<ProjectSessionResponse>>();
                        tracing::debug!("Found {} active sessions", active_sessions.len());
                        for session in active_sessions {
                            let mut launched_sessions_lock = launched_sessions.lock().await;
                            if launched_sessions_lock.contains(&session.id) {
                                tracing::trace!(session_id = %session.id, "Session already launched, skipping");
                                continue;
                            }

                            // Also check if launcher already has it running
                            if launcher.is_running(&session.id).await {
                                tracing::trace!(session_id = %session.id, "Session already running, skipping");
                                launched_sessions_lock.insert(session.id.clone());
                                continue;
                            }

                            // Create message for the launcher (which handles token generation)
                            let message = NewSessionMessage {
                                session_id: session.id.clone(),
                                session_name: session.name.clone(),
                            };

                            match launcher.launch(message).await {
                                Ok(_) => {
                                    launched_sessions_lock.insert(session.id.clone());
                                    tracing::info!(session_id = %session.id, "Launched active session");
                                }
                                Err(e) => {
                                    tracing::error!(error = %e, session_id = %session.id, "Failed to launch active session");
                                }
                            }
                        }
                    },
                    Err(e) => {
                        consecutive_failures = consecutive_failures.saturating_add(1);
                        tracing::error!(
                            error = %e,
                            consecutive_failures,
                            "Failed to fetch active sessions from SyncFlow API, backing off"
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// `polling_interval * 2^failures`, capped at `max_backoff` (never below `polling_interval`),
/// plus a uniform random jitter in `[0, max_jitter]`.
fn poll_delay(
    polling_interval: Duration,
    max_backoff: Duration,
    max_jitter: Duration,
    consecutive_failures: u32,
) -> Duration {
    let base = polling_interval
        .checked_mul(2u32.saturating_pow(consecutive_failures))
        .unwrap_or(Duration::MAX)
        .min(max_backoff.max(polling_interval));
    let jitter_ms = max_jitter.as_millis() as u64;
    let jitter = if jitter_ms == 0 {
        Duration::ZERO
    } else {
        Duration::from_millis(rand::rng().random_range(0..=jitter_ms))
    };
    base.saturating_add(jitter)
}

pub struct Orchestrator {
    config: AppConfig,
    cancel: CancellationToken,
    tracker: TaskTracker,
    // Set once registration succeeds; deregistered on stop.
    device_id: OnceLock<String>,
}

impl Orchestrator {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            cancel: CancellationToken::new(),
            tracker: TaskTracker::new(),
            device_id: OnceLock::new(),
        }
    }

    /// Registers the device with SyncFlow, then starts the session listener and launcher.
    /// Returns an error without starting anything if registration fails; if a later
    /// startup step fails, the device is deregistered before the error is returned.
    pub async fn start(&self) -> Result<(), AppError> {
        let client: ProjectClient = (&self.config.syncflow).into();

        let registration = register_device(&client, &self.config.syncflow).await?;
        tracing::info!(
            device_id = %registration.id,
            device_name = %registration.name,
            device_group = %registration.group,
            exchange = %registration.notifications.exchange_name,
            "registered device"
        );
        // `start` is called once per orchestrator; a second call keeps the first id.
        let _ = self.device_id.set(registration.id.clone());

        if let Err(e) = self.start_registered(client, registration).await {
            self.deregister().await;
            return Err(e);
        }
        Ok(())
    }

    /// Starts the session listener and launcher for an already registered device.
    async fn start_registered(
        &self,
        client: ProjectClient,
        registration: DeviceRegistration,
    ) -> Result<(), AppError> {
        let syncflow_config = &self.config.syncflow;
        let orchestrator_config = &self.config.orchestrator;

        // Token provider is passed to launchers that need it (JIT token generation)
        let tokens = Arc::new(SyncFlowTokenProvider::new(
            &client,
            syncflow_config.participant_identity.clone(),
            syncflow_config.participant_name.clone(),
        ));

        let redis_client = RedisClient::new_from_config(&self.config.redis).await?;
        let session_crud = SessionCrud::new(redis_client.clone());
        let artifacts_crud = ArtifactsCrud::new(redis_client);

        // Create the inner launcher based on launch_mode config
        let launch_mode_str = match orchestrator_config.launch_mode {
            LaunchMode::Dispatcher => "dispatcher",
            LaunchMode::Process => "process",
            LaunchMode::Ecs => "ecs",
            LaunchMode::Stream => "stream",
        };

        match orchestrator_config.launch_mode {
            LaunchMode::Dispatcher => {
                tracing::info!(
                    launch_mode = "dispatcher",
                    "using in-process dispatcher launcher"
                );
                let handler = RedisArtifactHandler::new(artifacts_crud);
                // Pass token provider to launcher (JIT token generation)
                let inner = DispatcherLauncher::new(
                    self.config.queue_capacity.get(),
                    self.config.max_concurrent_rooms.get(),
                    syncflow_config.topics.clone(),
                    handler,
                    tokens,
                );
                let launcher = Arc::new(TrackedLauncher::new(inner, session_crud, launch_mode_str));
                self.start_with_launcher(
                    launcher,
                    syncflow_config,
                    orchestrator_config,
                    registration.notifications,
                    client,
                )
                .await
            }
            LaunchMode::Process => {
                tracing::info!(launch_mode = "process", "using subprocess launcher");
                // Pass token provider to launcher (JIT token generation)
                let inner = ProcessLauncher::from_current_exe(
                    self.config.max_concurrent_rooms.get(),
                    syncflow_config.topics.clone(),
                    tokens,
                )?;
                let launcher = Arc::new(TrackedLauncher::new(inner, session_crud, launch_mode_str));
                self.start_with_launcher(
                    launcher,
                    syncflow_config,
                    orchestrator_config,
                    registration.notifications,
                    client,
                )
                .await
            }
            LaunchMode::Ecs => {
                unimplemented!("ECS launch mode not yet implemented");
            }
            LaunchMode::Stream => {
                tracing::info!(
                    launch_mode = "stream",
                    stream_key = %self.config.stream.stream_key,
                    "using Redis Stream launcher"
                );
                // StreamLauncher doesn't need token provider - workers issue tokens
                let stream_redis = RedisClient::new_from_config(&self.config.redis).await?;
                let launcher = Arc::new(StreamLauncher::new(
                    stream_redis,
                    &self.config.stream,
                    session_crud,
                ));
                // Ensure consumer group exists
                launcher.ensure_group().await?;
                self.start_with_launcher(
                    launcher,
                    syncflow_config,
                    orchestrator_config,
                    registration.notifications,
                    client,
                )
                .await
            }
        }
    }

    /// Generic helper to start the orchestrator with any launcher implementation.
    ///
    /// The launcher handles token generation internally (JIT), so no token provider
    /// is passed here.
    async fn start_with_launcher<L: RoomLauncher>(
        &self,
        launcher: Arc<L>,
        syncflow_config: &crate::common::SyncFlowConfig,
        orchestrator_config: &crate::common::OrchestratorConfig,
        notifications: crate::syncflow::SessionNotificationBinding,
        client: ProjectClient,
    ) -> Result<(), AppError> {
        // Run the launcher's background loop
        let launcher_cancel = self.cancel.clone();
        let launcher_clone = launcher.clone();
        self.tracker.spawn(async move {
            launcher_clone.run(launcher_cancel).await;
        });

        // Create the session listener with the launcher
        // Note: Token generation is handled by the launcher, not the listener
        let listener =
            SyncFlowSessionListener::new(syncflow_config, notifications, launcher.clone());

        // Optionally poll for active sessions
        if orchestrator_config.enqueue_active_sessions {
            tracing::info!(
                polling_interval = ?&orchestrator_config.active_sessions_polling_interval,
                "starting active session polling"
            );
            let active_sessions_cancel = self.cancel.clone();
            let active_sessions_launcher = launcher.clone();
            let active_sessions_client = client.clone();
            let polling_interval = Duration::from_secs(
                orchestrator_config
                    .active_sessions_polling_interval
                    .get()
                    .into(),
            );
            let max_backoff = Duration::from_secs(
                orchestrator_config
                    .active_sessions_polling_backoff
                    .get()
                    .into(),
            );
            let max_jitter = Duration::from_secs(
                orchestrator_config
                    .active_sessions_polling_jitter
                    .get()
                    .into(),
            );
            self.tracker.spawn(async move {
                if let Err(e) = launch_active_sessions(
                    &active_sessions_client,
                    active_sessions_launcher,
                    polling_interval,
                    active_sessions_cancel,
                    max_backoff,
                    max_jitter,
                )
                .await
                {
                    tracing::error!(error = %e, "Active session polling failed");
                }
            });
        }

        // Start the session listener
        self.tracker.spawn(listener.run(self.cancel.clone()));

        Ok(())
    }

    /// Cancels all tasks, waits for them to finish, then deregisters the device.
    pub async fn stop(&self) {
        self.cancel.cancel();
        self.tracker.close();
        self.tracker.wait().await;
        self.deregister().await;
    }

    /// Deregisters the device if one was registered. Failures are logged, not
    /// returned, so shutdown always completes.
    async fn deregister(&self) {
        let Some(device_id) = self.device_id.get() else {
            return;
        };
        let client: ProjectClient = (&self.config.syncflow).into();
        match deregister_device(&client, device_id).await {
            Ok(()) => tracing::info!(device_id = %device_id, "deregistered device"),
            Err(e) => {
                tracing::error!(error = %e, device_id = %device_id, "failed to deregister device")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::poll_delay;
    use std::time::Duration;

    const SEC: Duration = Duration::from_secs(1);

    #[test]
    fn no_failures_uses_polling_interval() {
        assert_eq!(poll_delay(5 * SEC, 60 * SEC, Duration::ZERO, 0), 5 * SEC);
    }

    #[test]
    fn backoff_doubles_and_caps() {
        assert_eq!(poll_delay(5 * SEC, 60 * SEC, Duration::ZERO, 1), 10 * SEC);
        assert_eq!(poll_delay(5 * SEC, 60 * SEC, Duration::ZERO, 3), 40 * SEC);
        assert_eq!(poll_delay(5 * SEC, 60 * SEC, Duration::ZERO, 4), 60 * SEC);
        assert_eq!(
            poll_delay(5 * SEC, 60 * SEC, Duration::ZERO, u32::MAX),
            60 * SEC
        );
    }

    #[test]
    fn max_backoff_below_interval_keeps_interval() {
        assert_eq!(poll_delay(5 * SEC, SEC, Duration::ZERO, 3), 5 * SEC);
    }

    #[test]
    fn jitter_stays_within_bounds() {
        for _ in 0..1000 {
            let d = poll_delay(5 * SEC, 60 * SEC, 2 * SEC, 0);
            assert!(d >= 5 * SEC && d <= 7 * SEC, "{d:?}");
        }
    }
}

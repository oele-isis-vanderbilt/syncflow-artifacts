use crate::{
    common::{AppConfig, Claim, InProcessSessionQueue, NewSyncFlowSession, SessionQueue},
    dispatcher::Dispatcher,
    error::AppError,
    livekit::LivekitRoomRunner,
    syncflow::{
        SessionTokenProvider, SyncFlowSessionListener, SyncFlowTokenProvider, register_device,
    },
};
use rand::RngExt;
use std::sync::Arc;
use std::time::Duration;
use syncflow_client::ProjectClient;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use syncflow_shared::device_models::NewSessionMessage;
use syncflow_shared::project_models::ProjectSessionResponse;

/// Polls the SyncFlow project API for active sessions and enqueues them for processing.
///
/// Polls once immediately, then every `polling_interval`. After consecutive fetch failures the delay doubles
/// per failure, capped at `max_backoff`, and resets on the next successful fetch.
/// A random jitter in `[0, max_jitter]` is added to every delay so multiple
/// orchestrators don't poll in lockstep.
pub async fn enqueue_active_sessions(
    client: &ProjectClient,
    session_queue: Arc<impl SessionQueue<NewSyncFlowSession, Claim>>,
    polling_interval: Duration,
    cancel_token: CancellationToken,
    tokens_issuer: Arc<impl SessionTokenProvider>,
    max_backoff: Duration,
    max_jitter: Duration,
) -> Result<(), AppError> {
    let mut consecutive_failures: u32 = 0;
    let enqueued_sessions = Arc::new(tokio::sync::Mutex::new(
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
                        println!("Found {} active sessions: {:?}", active_sessions.len(), active_sessions);
                        for session in active_sessions {
                            let mut enqueued_sessions_lock = enqueued_sessions.lock().await;
                            if enqueued_sessions_lock.contains(&session.id) {
                                tracing::trace!(session_id = %session.id, "Session already enqueued, skipping");
                                continue;
                            }
                            enqueued_sessions_lock.insert(session.id.clone());
                            let token = tokens_issuer.issue(&NewSessionMessage {
                                session_id: session.id.clone(),
                                session_name: session.name.clone(),
                            }).await;

                            match token {
                                Ok(token) => {
                                    let new_syncflow_session = NewSyncFlowSession {
                                        session_id: session.id.clone(),
                                        livekit_server_url: token.livekit_server_url,
                                        join_token: token.join_token,
                                        participant_id: token.participant_id,
                                        participant_name: token.participant_name,
                                    };
                                    tracing::info!(session_id = %session.id, "Issued token for active session");
                                    let result = session_queue.push(new_syncflow_session).await;
                                    if let Err(e) = result {
                                        tracing::error!(error = %e, session_id = %session.id, "Failed to enqueue active session");
                                    } else {
                                        tracing::info!(session_id = %session.id, "Enqueued active session");
                                    }
                                }
                                Err(e) => {
                                    tracing::error!(error = %e, session_id = %session.id, "Failed to issue token for active session");
                                    continue; // Skip to the next session if token issuance fails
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
}

impl Orchestrator {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            cancel: CancellationToken::new(),
            tracker: TaskTracker::new(),
        }
    }

    /// Registers the device with SyncFlow, then starts the session listener and dispatcher.
    /// Returns an error without starting anything if registration fails.
    pub async fn start(&self) -> Result<(), AppError> {
        let syncflow_config = &self.config.syncflow;
        let orchestrator_config = &self.config.orchestrator;
        let client: ProjectClient = syncflow_config.into();

        let registration = register_device(&client, syncflow_config).await?;
        tracing::info!(
            device_id = %registration.id,
            device_name = %registration.name,
            device_group = %registration.group,
            exchange = %registration.notifications.exchange_name,
            "registered device"
        );

        let queue = Arc::new(InProcessSessionQueue::new(self.config.queue_capacity.get()));
        let tokens = Arc::new(SyncFlowTokenProvider::new(
            &client,
            syncflow_config.participant_identity.clone(),
            syncflow_config.participant_name.clone(),
        ));

        let listener = SyncFlowSessionListener::new(
            syncflow_config,
            registration.notifications,
            queue.clone(),
            tokens.clone(),
        );

        if orchestrator_config.enqueue_active_sessions {
            tracing::info!(
                polling_interval = ?&orchestrator_config.active_sessions_polling_interval,
                "starting active session polling"
            );
            let active_sessions_cancel = self.cancel.clone();
            let active_sessions_queue = queue.clone();
            let active_sessions_client = client.clone();
            let active_sessions_tokens = tokens.clone();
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
                if let Err(e) = enqueue_active_sessions(
                    &active_sessions_client,
                    active_sessions_queue,
                    polling_interval,
                    active_sessions_cancel,
                    active_sessions_tokens,
                    max_backoff,
                    max_jitter,
                )
                .await
                {
                    tracing::error!(error = %e, "Active session polling failed");
                }
            });
        }

        let room_runner = LivekitRoomRunner::new(syncflow_config.topics.clone());
        let dispatcher = Dispatcher::new(
            queue,
            Arc::new(room_runner),
            self.config.max_concurrent_rooms.get(),
        );

        self.tracker.spawn(listener.run(self.cancel.clone()));

        let cancel = self.cancel.clone();
        self.tracker
            .spawn(async move { dispatcher.run(cancel).await });

        Ok(())
    }

    pub async fn stop(&self) {
        self.cancel.cancel();
        self.tracker.close();
        self.tracker.wait().await;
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

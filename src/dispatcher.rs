use std::sync::Arc;

use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::Instrument;

use crate::common::{Claim, NewSyncFlowSession, SessionQueue};
use crate::livekit::{RoomGuard, RoomHandle, RoomRegistry, RoomRunner};

pub struct Dispatcher<Q, R> {
    queue: Arc<Q>,
    runner: Arc<R>,
    registry: RoomRegistry,
    semaphore: Arc<Semaphore>,
    tracker: TaskTracker,
}

impl<Q, R> Dispatcher<Q, R>
where
    Q: SessionQueue<NewSyncFlowSession, Claim>,
    R: RoomRunner,
{
    pub fn new(queue: Arc<Q>, runner: Arc<R>, max_concurrent_rooms: usize) -> Self {
        Self {
            queue,
            runner,
            registry: RoomRegistry::new(),
            semaphore: Arc::new(Semaphore::new(max_concurrent_rooms)),
            tracker: TaskTracker::new(),
        }
    }

    pub fn running_count(&self) -> usize {
        self.registry.running_count()
    }

    #[tracing::instrument(name = "dispatcher", skip_all)]
    pub async fn run(&self, cancel: CancellationToken) {
        loop {
            let permit = tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    break;
                }

                permit = self.semaphore.clone().acquire_owned() => {
                    match permit {
                        Ok(permit) => permit,
                        Err(_) => {
                            // Semaphore closed, no more permits can be acquired.
                            break;
                        }
                    }
                }
            };

            let pulled = tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    break;
                }
                pulled = self.queue.pull() => pulled
            };

            match pulled {
                Ok(claim) => {
                    let room_cancel_token = cancel.child_token();
                    let handle = RoomHandle {
                        cancel: room_cancel_token.clone(),
                    };

                    let is_new_entry = self
                        .registry
                        .try_insert(claim.session.session_id.clone(), handle);

                    if !is_new_entry {
                        tracing::debug!(
                            session_id = %claim.session.session_id,
                            "session already running, skipping"
                        );
                        drop(permit);
                        continue;
                    } else {
                        let runner = self.runner.clone();
                        let registry = self.registry.clone();
                        let tracker = self.tracker.clone();
                        let claims_cloned = claim.clone();
                        let session_id = claims_cloned.session.session_id.clone();

                        let span = tracing::info_span!("room", session_id = %session_id);
                        tracker.spawn(
                            async move {
                                let _guard = RoomGuard::new(session_id.clone(), registry, permit);
                                tracing::info!("room started");
                                let outcome =
                                    runner.run(claims_cloned.session, room_cancel_token).await;
                                tracing::info!(?outcome, "room finished");
                            }
                            .instrument(span),
                        );

                        tracing::debug!(running = self.running_count(), "dispatched room");

                        if let Err(e) = self.queue.ack(&claim).await {
                            tracing::error!(
                                session_id = %claim.session.session_id,
                                error = %e,
                                "failed to ack claim"
                            );
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!(error = %e, "session queue closed, stopping dispatcher");
                    drop(permit);
                    break;
                }
            }
        }

        tracing::info!(
            running = self.running_count(),
            "waiting for running rooms to finish"
        );
        self.tracker.close();
        self.tracker.wait().await;
        tracing::info!("dispatcher stopped");
    }
}

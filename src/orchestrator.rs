use crate::{
    common::{AppConfig, InProcessSessionQueue},
    dispatcher::Dispatcher,
    error::AppError,
    livekit::LivekitRoomRunner,
    syncflow::SyncFlowSessionListener,
};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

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

    pub async fn start(&self) -> Result<(), AppError> {
        let cancel_token = self.cancel.clone();
        let syncflow_config = self.config.syncflow.clone();
        self.tracker.spawn(async move {
            let queue = Arc::new(InProcessSessionQueue::new(100));

            let mut session_listner = SyncFlowSessionListener::new(&syncflow_config, queue.clone());

            let room_runner = LivekitRoomRunner { topics: vec![] };

            let dispatcher = Dispatcher::new(queue.clone(), Arc::new(room_runner), 100);

            if let Err(e) = session_listner.initialize(cancel_token.clone()).await {
                eprintln!("Failed to initialize session listener: {e}");
                return;
            }
            dispatcher.run(cancel_token.clone()).await;
        });

        Ok(())
    }

    pub async fn stop(&self) {
        self.cancel.cancel();
        self.tracker.close();
        self.tracker.wait().await;
    }
}

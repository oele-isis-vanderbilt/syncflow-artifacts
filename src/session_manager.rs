use crate::redis::RedisClient;
use crate::syncflow::ClonableNewSessionMessage;

use dashmap::DashMap;


#[derive(Debug)]
pub struct SessionManager {
    redis_client: RedisClient,
    session_rx: tokio::sync::broadcast::Receiver<ClonableNewSessionMessage>,
    // sessions_map: DashMap<String
}


impl SessionManager {
    fn new(redis_client: RedisClient, session_rx: tokio::sync::broadcast::Receiver<ClonableNewSessionMessage>) -> Self {
        Self {
            redis_client,
            session_rx,
            // sessions_map: DashMap::new(),
        }
    }

    async fn initialize(&mut self) -> Result<(), crate::error::AppError> {
        // Initialize the session manager
        // Subscribe to the session_rx channel and listen for new session messages
        let mut session_rx = self.session_rx.resubscribe();

        // tokio::spawn()
        Ok(())
    }
}
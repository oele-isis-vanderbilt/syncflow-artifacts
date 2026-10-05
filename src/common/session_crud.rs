use std::sync::Arc;
use tokio::sync::Mutex;

use crate::{
    common::SessionRecord,
    redis::{ClientError, RedisClient},
};

const SESSIONS_ACTIVE_KEY: &str = "sessions:active";
const SESSIONS_ALL_KEY: &str = "sessions:all";

#[derive(Clone)]
pub struct SessionCrud {
    redis_client: Arc<Mutex<RedisClient>>,
}

impl SessionCrud {
    pub fn new(redis_client: RedisClient) -> Self {
        SessionCrud {
            redis_client: Arc::new(Mutex::new(redis_client)),
        }
    }

    /// Records a session as queued (published to Redis Stream, awaiting worker).
    /// Used by StreamLauncher when publishing sessions for workers to claim.
    pub async fn session_queued(&self, record: &SessionRecord) -> Result<(), ClientError> {
        let key = format!("session:{}", record.session_id);
        let score = record.started_at as f64;

        let mut client = self.redis_client.lock().await;

        // Add to active sessions (will be updated when worker claims it)
        client
            .put_json_with_zset(SESSIONS_ACTIVE_KEY, &key, score, record, None)
            .await?;

        // Add to all sessions (with TTL for history cleanup)
        client
            .add_to_zset(SESSIONS_ALL_KEY, &key, score, None)
            .await
    }

    /// Records a session as started (launching state).
    /// Adds to both active and all sessions sorted sets.
    pub async fn session_started(&self, record: &SessionRecord) -> Result<(), ClientError> {
        let key = format!("session:{}", record.session_id);
        let score = record.started_at as f64;

        let mut client = self.redis_client.lock().await;

        // Add to active sessions (no TTL - removed when stopped)
        client
            .put_json_with_zset(SESSIONS_ACTIVE_KEY, &key, score, record, None)
            .await?;

        // Add to all sessions (with TTL for history cleanup)
        client
            .add_to_zset(SESSIONS_ALL_KEY, &key, score, None)
            .await
    }

    /// Updates session status to running.
    pub async fn session_running(&self, session_id: &str) -> Result<bool, ClientError> {
        let key = format!("session:{}", session_id);
        let mut client = self.redis_client.lock().await;
        client
            .update_json::<SessionRecord>(&key, |record| {
                record.status = crate::common::SessionStatus::Running;
            })
            .await
    }

    /// Updates session status to a specific value.
    pub async fn update_status(
        &self,
        session_id: &str,
        status: crate::common::SessionStatus,
    ) -> Result<bool, ClientError> {
        let key = format!("session:{}", session_id);
        let mut client = self.redis_client.lock().await;
        client
            .update_json::<SessionRecord>(&key, |record| {
                record.status = status.clone();
            })
            .await
    }

    /// Marks session as stopped/failed and removes from active set.
    pub async fn session_stopped(
        &self,
        session_id: &str,
        failed: bool,
    ) -> Result<bool, ClientError> {
        let key = format!("session:{}", session_id);
        let now = chrono::Utc::now().timestamp_millis();

        let mut client = self.redis_client.lock().await;

        let updated = client
            .update_json::<SessionRecord>(&key, |record| {
                record.status = if failed {
                    crate::common::SessionStatus::Failed
                } else {
                    crate::common::SessionStatus::Stopped
                };
                record.ended_at = Some(now);
            })
            .await?;

        if updated {
            // Remove from active sessions set
            client.remove_from_zset(SESSIONS_ACTIVE_KEY, &key).await?;
        }

        Ok(updated)
    }

    /// Get a session by ID.
    pub async fn get_session(
        &self,
        session_id: &str,
    ) -> Result<Option<SessionRecord>, ClientError> {
        let key = format!("session:{}", session_id);
        let mut client = self.redis_client.lock().await;
        client.get_json(&key).await
    }

    /// List all active sessions (launching + running).
    pub async fn list_active_sessions(&self) -> Result<Vec<SessionRecord>, ClientError> {
        let mut client = self.redis_client.lock().await;
        client.get_json_by_zset(SESSIONS_ACTIVE_KEY).await
    }

    /// List all sessions (active + stopped/failed within TTL).
    pub async fn list_all_sessions(&self) -> Result<Vec<SessionRecord>, ClientError> {
        let mut client = self.redis_client.lock().await;
        client.get_json_by_zset(SESSIONS_ALL_KEY).await
    }
}

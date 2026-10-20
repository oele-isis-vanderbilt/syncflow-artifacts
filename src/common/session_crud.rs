use std::sync::Arc;
use tokio::sync::Mutex;

use crate::{
    common::SessionRecord,
    redis::{
        ClientError, RedisClient,
        keys::{self, SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY},
    },
};

/// How many of the newest active-index entries `latest_active_session` checks for a record.
const LATEST_SESSION_CANDIDATES: usize = 5;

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
        self.record_session(record).await
    }

    /// Records a session as started (launching state).
    /// Adds to both active and all sessions sorted sets.
    pub async fn session_started(&self, record: &SessionRecord) -> Result<(), ClientError> {
        self.record_session(record).await
    }

    /// Writes the session record, then adds it to the active and all-sessions indexes.
    ///
    /// Not atomic: the global indexes live in a different cluster slot than the
    /// `{session:<sid>}` record, so they can't share a `MULTI`. The record is written
    /// first so an index never points at a record that doesn't exist yet.
    async fn record_session(&self, record: &SessionRecord) -> Result<(), ClientError> {
        let key = keys::session_key(&record.session_id)?;
        let score = record.started_at as f64;

        let mut client = self.redis_client.lock().await;
        client.put_json(&key, record).await?;
        client
            .add_to_zset(SESSIONS_ACTIVE_KEY, &key, score, None)
            .await?;
        client
            .add_to_zset(SESSIONS_ALL_KEY, &key, score, None)
            .await
    }

    /// Updates session status to running.
    pub async fn session_running(&self, session_id: &str) -> Result<bool, ClientError> {
        let key = keys::session_key(session_id)?;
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
        let key = keys::session_key(session_id)?;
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
        let key = keys::session_key(session_id)?;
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
        let key = keys::session_key(session_id)?;
        let mut client = self.redis_client.lock().await;
        client.get_json(&key).await
    }

    /// List all active sessions (launching + running).
    pub async fn list_active_sessions(&self) -> Result<Vec<SessionRecord>, ClientError> {
        let mut client = self.redis_client.lock().await;
        client.get_json_by_zset(SESSIONS_ACTIVE_KEY).await
    }

    /// The most recently started active session, or `None` when no session is active.
    ///
    /// Looks at the newest few entries of the active index and skips any whose record
    /// has already expired (e.g. left behind by a crashed worker).
    pub async fn latest_active_session(&self) -> Result<Option<SessionRecord>, ClientError> {
        let mut client = self.redis_client.lock().await;
        let keys = client
            .zset_members_rev(SESSIONS_ACTIVE_KEY, LATEST_SESSION_CANDIDATES)
            .await?;
        for key in keys {
            if let Some(record) = client.get_json::<SessionRecord>(&key).await? {
                return Ok(Some(record));
            }
            tracing::debug!(key = %key, "active session index entry has no record, skipping");
        }
        Ok(None)
    }

    /// List all sessions (active + stopped/failed within TTL).
    pub async fn list_all_sessions(&self) -> Result<Vec<SessionRecord>, ClientError> {
        let mut client = self.redis_client.lock().await;
        client.get_json_by_zset(SESSIONS_ALL_KEY).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::{RedisConfig, SessionStatus};

    async fn crud() -> SessionCrud {
        let config = RedisConfig::build(Some(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/config.test.toml"
            )
            .to_string(),
        ))
        .unwrap();
        SessionCrud::new(RedisClient::new_from_config(&config).await.unwrap())
    }

    fn record(session_id: &str) -> SessionRecord {
        SessionRecord {
            session_id: session_id.to_string(),
            status: SessionStatus::Queued,
            livekit_server_url: "wss://livekit.test".to_string(),
            participant_id: "listener".to_string(),
            participant_name: None,
            launch_mode: "stream".to_string(),
            started_at: chrono::Utc::now().timestamp_millis(),
            ended_at: None,
        }
    }

    #[tokio::test]
    async fn latest_active_session_is_newest_with_a_record() {
        let crud = crud().await;
        // Far-future start times rank above any other session in the shared test Redis.
        let base = chrono::Utc::now().timestamp_millis() + 10 * 365 * 24 * 3_600_000;
        let (older, newer) = (
            uuid::Uuid::new_v4().to_string(),
            uuid::Uuid::new_v4().to_string(),
        );
        for (sid, started_at) in [(&older, base), (&newer, base + 1_000)] {
            crud.session_started(&SessionRecord {
                started_at,
                ..record(sid)
            })
            .await
            .unwrap();
        }
        // An index entry whose record is gone, newer than both.
        let orphan = keys::session_key(&uuid::Uuid::new_v4().to_string()).unwrap();
        crud.redis_client
            .lock()
            .await
            .add_to_zset(SESSIONS_ACTIVE_KEY, &orphan, (base + 2_000) as f64, None)
            .await
            .unwrap();

        let latest = crud.latest_active_session().await.unwrap().unwrap();
        assert_eq!(latest.session_id, newer);

        crud.session_stopped(&newer, false).await.unwrap();
        let latest = crud.latest_active_session().await.unwrap().unwrap();
        assert_eq!(latest.session_id, older);

        crud.session_stopped(&older, false).await.unwrap();
        crud.redis_client
            .lock()
            .await
            .remove_from_zset(SESSIONS_ACTIVE_KEY, &orphan)
            .await
            .unwrap();
        let latest = crud.latest_active_session().await.unwrap();
        assert!(latest.is_none_or(|r| r.session_id != older && r.session_id != newer));
    }

    #[tokio::test]
    async fn queued_session_is_listed_and_stopped_session_leaves_active() {
        let crud = crud().await;
        let session_id = uuid::Uuid::new_v4().to_string();
        crud.session_queued(&record(&session_id)).await.unwrap();

        let stored = crud.get_session(&session_id).await.unwrap().unwrap();
        assert_eq!(stored.status, SessionStatus::Queued);
        let in_list = |list: &[SessionRecord]| list.iter().any(|r| r.session_id == session_id);
        assert!(in_list(&crud.list_active_sessions().await.unwrap()));
        assert!(in_list(&crud.list_all_sessions().await.unwrap()));

        assert!(crud.session_running(&session_id).await.unwrap());
        assert!(crud.session_stopped(&session_id, false).await.unwrap());

        let stored = crud.get_session(&session_id).await.unwrap().unwrap();
        assert_eq!(stored.status, SessionStatus::Stopped);
        assert!(stored.ended_at.is_some());
        assert!(!in_list(&crud.list_active_sessions().await.unwrap()));
        assert!(in_list(&crud.list_all_sessions().await.unwrap()));
    }

    #[tokio::test]
    async fn rejects_session_id_that_breaks_hash_tag() {
        let crud = crud().await;
        assert!(matches!(
            crud.session_started(&record("bad{id")).await,
            Err(ClientError::InvalidKeyComponent { .. })
        ));
        assert!(matches!(
            crud.get_session("bad}id").await,
            Err(ClientError::InvalidKeyComponent { .. })
        ));
    }
}

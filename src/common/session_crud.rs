use std::sync::Arc;
use tokio::sync::Mutex;

use crate::{
    common::SessionRecord,
    redis::{
        ClientError, RedisClient,
        keys::{self, SESSIONS_ACTIVE_KEY, SESSIONS_ALL_KEY},
    },
};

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

    /// IDs of up to `limit` active sessions, most recently started first.
    ///
    /// Reads only the active index, so it may include sessions whose record already
    /// expired; their artifact reads simply come back empty.
    pub async fn list_active_session_ids(&self, limit: usize) -> Result<Vec<String>, ClientError> {
        let mut client = self.redis_client.lock().await;
        let members = client.zset_members_rev(SESSIONS_ACTIVE_KEY, limit).await?;
        drop(client);
        Ok(members
            .iter()
            .filter_map(|key| {
                let sid = keys::session_id_from_key(key);
                if sid.is_none() {
                    tracing::warn!(key = %key, "unexpected member in active sessions index");
                }
                sid.map(str::to_owned)
            })
            .collect())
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
    async fn queued_session_is_listed_and_stopped_session_leaves_active() {
        let crud = crud().await;
        let session_id = uuid::Uuid::new_v4().to_string();
        crud.session_queued(&record(&session_id)).await.unwrap();

        let stored = crud.get_session(&session_id).await.unwrap().unwrap();
        assert_eq!(stored.status, SessionStatus::Queued);
        let in_list = |list: &[SessionRecord]| list.iter().any(|r| r.session_id == session_id);
        assert!(in_list(&crud.list_active_sessions().await.unwrap()));
        assert!(in_list(&crud.list_all_sessions().await.unwrap()));
        let active_ids = crud.list_active_session_ids(usize::MAX).await.unwrap();
        assert!(active_ids.contains(&session_id));
        assert!(crud.list_active_session_ids(0).await.unwrap().is_empty());

        assert!(crud.session_running(&session_id).await.unwrap());
        assert!(crud.session_stopped(&session_id, false).await.unwrap());

        let stored = crud.get_session(&session_id).await.unwrap().unwrap();
        assert_eq!(stored.status, SessionStatus::Stopped);
        assert!(stored.ended_at.is_some());
        assert!(!in_list(&crud.list_active_sessions().await.unwrap()));
        assert!(in_list(&crud.list_all_sessions().await.unwrap()));
        let active_ids = crud.list_active_session_ids(usize::MAX).await.unwrap();
        assert!(!active_ids.contains(&session_id));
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

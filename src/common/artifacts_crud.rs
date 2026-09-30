use crate::{
    common::Artifact,
    redis::{ClientError, RedisClient},
};
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum ArtifactsCrudError {
    #[error("Missing Field: {0}")]
    MissingField(String),

    #[error(transparent)]
    RedisClient(#[from] ClientError),
}

#[derive(Clone)]
pub struct ArtifactsCrud {
    redis_client: Arc<Mutex<RedisClient>>,
}

impl ArtifactsCrud {
    pub fn new(redis_client: RedisClient) -> Self {
        ArtifactsCrud {
            redis_client: Arc::new(Mutex::new(redis_client)),
        }
    }

    pub async fn store_artifact(&self, artifact: &Artifact) -> Result<String, ArtifactsCrudError> {
        let base = artifact.base();
        let artifact_id = Uuid::new_v4().to_string();
        let session_id = base
            .session_id
            .as_ref()
            .ok_or_else(|| ArtifactsCrudError::MissingField("session_id".to_owned()))?;
        let timestamp_ms = base.timestamp_utc.timestamp_millis();

        let key = format!(
            "artifact:{}:{}:{}:{}",
            base.kind, session_id, base.participant_id, artifact_id
        );
        let index_key = format!(
            "idx:artifact:{}:{}:{}",
            base.kind, session_id, base.participant_id
        );

        let mut client = self.redis_client.lock().await;

        // Store the artifact in Redis as JSON
        client.put_json(&key, artifact).await?;

        // Add the full key to sorted set for indexing by timestamp
        client
            .add_to_zset(&index_key, &key, timestamp_ms as f64, None)
            .await?;

        Ok(artifact_id)
    }

    pub async fn get_participant_artifacts(
        &self,
        kind: &str,
        session_id: &str,
        participant_id: &str,
        start_ts: Option<i64>,
        end_ts: Option<i64>,
    ) -> Result<Vec<Artifact>, ArtifactsCrudError> {
        let start = start_ts.unwrap_or(0) as f64;
        let end = end_ts.map(|t| t as f64).unwrap_or(f64::INFINITY);

        let index_key = format!("idx:artifact:{}:{}:{}", kind, session_id, participant_id);
        let mut client = self.redis_client.lock().await;
        let artifacts = client.get_entries_between(&index_key, start, end).await?;

        Ok(artifacts)
    }
}

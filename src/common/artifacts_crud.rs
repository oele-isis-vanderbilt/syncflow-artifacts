use crate::{
    common::Artifact,
    redis::{ClientError, KeyTtl, RedisClient, keys},
};
use std::{collections::HashSet, sync::Arc};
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

    /// Stores an artifact under a fresh UUID with the configured TTL; returns the ID.
    pub async fn store_artifact(&self, artifact: &Artifact) -> Result<String, ArtifactsCrudError> {
        let artifact_id = Uuid::new_v4().to_string();
        self.store_artifact_with(artifact, &artifact_id, KeyTtl::Default)
            .await?;
        Ok(artifact_id)
    }

    /// Stores an artifact under the given ID and expiry, overwriting any artifact with that ID.
    pub async fn store_artifact_with(
        &self,
        artifact: &Artifact,
        artifact_id: &str,
        ttl: KeyTtl,
    ) -> Result<(), ArtifactsCrudError> {
        let base = artifact.base();
        let session_id = base
            .session_id
            .as_ref()
            .ok_or_else(|| ArtifactsCrudError::MissingField("session_id".to_owned()))?;
        let timestamp_ms = artifact.score_timestamp().timestamp_millis();

        let kind = base.kind.to_string();
        let key = keys::artifact_key(session_id, &kind, &base.participant_id, artifact_id)?;
        let index_key = keys::artifact_index_key(session_id, &kind, &base.participant_id)?;

        // One transaction: the artifact and its index entry share the session's hash tag.
        let mut client = self.redis_client.lock().await;
        client
            .put_json_indexed(&key, &index_key, timestamp_ms as f64, artifact, ttl)
            .await?;

        Ok(())
    }

    /// Deletes a participant's artifacts of one kind in a session except `keep_ids`;
    /// returns how many were deleted.
    pub async fn prune_participant_artifacts(
        &self,
        kind: &str,
        session_id: &str,
        participant_id: &str,
        keep_ids: &[String],
    ) -> Result<usize, ArtifactsCrudError> {
        let index_key = keys::artifact_index_key(session_id, kind, participant_id)?;
        let keep = keep_ids
            .iter()
            .map(|id| keys::artifact_key(session_id, kind, participant_id, id))
            .collect::<Result<HashSet<_>, _>>()?;
        let mut client = self.redis_client.lock().await;
        Ok(client.prune_index(&index_key, &keep).await?)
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

        let index_key = keys::artifact_index_key(session_id, kind, participant_id)?;
        let mut client = self.redis_client.lock().await;
        let artifacts = client.get_entries_between(&index_key, start, end).await?;

        Ok(artifacts)
    }

    /// Reads a participant's artifacts of one kind from each of `session_ids` and merges them,
    /// ordered by score timestamp (ties broken by session ID).
    ///
    /// Each session lives in its own cluster slot, so this is one read per session rather than
    /// a multi-key command. Session IDs that can't form a key are skipped.
    pub async fn get_participant_artifacts_merged(
        &self,
        kind: &str,
        session_ids: &[String],
        participant_id: &str,
        start_ts: Option<i64>,
        end_ts: Option<i64>,
    ) -> Result<Vec<Artifact>, ArtifactsCrudError> {
        let mut merged = Vec::new();
        for session_id in session_ids {
            match self
                .get_participant_artifacts(kind, session_id, participant_id, start_ts, end_ts)
                .await
            {
                Ok(artifacts) => merged.extend(artifacts),
                Err(ArtifactsCrudError::RedisClient(ClientError::InvalidKeyComponent {
                    ..
                })) => {
                    tracing::warn!(session_id = %session_id, "skipping session with invalid id");
                }
                Err(e) => return Err(e),
            }
        }
        merged.sort_by(|a, b| {
            a.score_timestamp()
                .cmp(&b.score_timestamp())
                .then_with(|| a.base().session_id.cmp(&b.base().session_id))
        });
        Ok(merged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::RedisConfig;

    const TRANSCRIPT_FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/transcript_artifact.json"
    ));

    async fn crud() -> ArtifactsCrud {
        let config = RedisConfig::build(Some(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/config.test.toml"
            )
            .to_string(),
        ))
        .unwrap();
        ArtifactsCrud::new(RedisClient::new_from_config(&config).await.unwrap())
    }

    /// A transcript whose speech starts at `track_start_ms`. Its publish time runs in reverse
    /// order, so ordering and ranges only pass if they follow the track start.
    fn transcript(session_id: &str, track_start_ms: i64) -> Artifact {
        let mut artifact: Artifact = serde_json::from_str(TRANSCRIPT_FIXTURE).unwrap();
        artifact.set_session_id(session_id.to_string());
        let Artifact::Transcript(t) = &mut artifact;
        t.track_timestamp_start_utc = chrono::DateTime::from_timestamp_millis(track_start_ms);
        t.base.timestamp_utc =
            chrono::DateTime::from_timestamp_millis(100_000 - track_start_ms).unwrap();
        artifact
    }

    #[tokio::test]
    async fn stores_and_reads_artifacts_by_time_range() {
        let crud = crud().await;
        let session_id = Uuid::new_v4().to_string();
        for ts in [1_000, 2_000, 3_000, 4_000] {
            crud.store_artifact(&transcript(&session_id, ts))
                .await
                .unwrap();
        }

        let all = crud
            .get_participant_artifacts("transcript", &session_id, "umesh", None, None)
            .await
            .unwrap();
        assert_eq!(all.len(), 4);

        let ranged = crud
            .get_participant_artifacts("transcript", &session_id, "umesh", Some(2_000), Some(3_000))
            .await
            .unwrap();
        let stamps: Vec<i64> = ranged
            .iter()
            .map(|a| a.score_timestamp().timestamp_millis())
            .collect();
        assert_eq!(stamps, vec![2_000, 3_000]);
    }

    #[tokio::test]
    async fn merges_artifacts_across_sessions_in_time_order() {
        let crud = crud().await;
        let (s1, s2) = (Uuid::new_v4().to_string(), Uuid::new_v4().to_string());
        for (sid, ts) in [(&s1, 1_000), (&s2, 2_000), (&s1, 3_000), (&s2, 4_000)] {
            crud.store_artifact(&transcript(sid, ts)).await.unwrap();
        }
        let sessions = vec![s1.clone(), s2.clone(), "bad}id".to_string()];

        let merged = crud
            .get_participant_artifacts_merged("transcript", &sessions, "umesh", None, None)
            .await
            .unwrap();
        let got: Vec<(i64, String)> = merged
            .iter()
            .map(|a| {
                (
                    a.score_timestamp().timestamp_millis(),
                    a.base().session_id.clone().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                (1_000, s1.clone()),
                (2_000, s2.clone()),
                (3_000, s1.clone()),
                (4_000, s2.clone())
            ]
        );

        let ranged = crud
            .get_participant_artifacts_merged(
                "transcript",
                &sessions,
                "umesh",
                Some(2_000),
                Some(3_000),
            )
            .await
            .unwrap();
        assert_eq!(ranged.len(), 2);

        let none = crud
            .get_participant_artifacts_merged("transcript", &[], "umesh", None, None)
            .await
            .unwrap();
        assert!(none.is_empty());
    }

    #[tokio::test]
    async fn falls_back_to_timestamp_utc_when_track_start_missing() {
        let crud = crud().await;
        let session_id = Uuid::new_v4().to_string();
        let mut artifact = transcript(&session_id, 1_000);
        let Artifact::Transcript(t) = &mut artifact;
        t.track_timestamp_start_utc = None;
        t.base.timestamp_utc = chrono::DateTime::from_timestamp_millis(5_000).unwrap();
        crud.store_artifact(&artifact).await.unwrap();

        let found = crud
            .get_participant_artifacts("transcript", &session_id, "umesh", Some(5_000), Some(5_000))
            .await
            .unwrap();
        assert_eq!(found.len(), 1);
    }

    #[tokio::test]
    async fn rejects_session_id_that_breaks_hash_tag() {
        let crud = crud().await;
        let result = crud.store_artifact(&transcript("bad}id", 1_000)).await;
        assert!(matches!(
            result,
            Err(ArtifactsCrudError::RedisClient(
                ClientError::InvalidKeyComponent { .. }
            ))
        ));
    }
}

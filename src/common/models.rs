use redis_macros::{FromRedisValue, ToRedisArgs};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt::Display;
use ts_rs::TS;

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    PartialEq,
    Eq,
    Hash,
    FromRedisValue,
    ToRedisArgs,
    Default,
    TS,
)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub enum ArtifactKind {
    #[default]
    Transcript,
}

impl Display for ArtifactKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArtifactKind::Transcript => write!(f, "transcript"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRedisValue, ToRedisArgs, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct WordInfo {
    pub word: String,
    pub start_time: f64,
    pub end_time: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRedisValue, ToRedisArgs, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct BaseArtifact {
    pub session_id: Option<String>,
    pub topic: String,
    pub kind: ArtifactKind,
    pub provider: String,
    pub timestamp_utc: chrono::DateTime<chrono::Utc>,
    pub participant_id: String,
    /// Raw LiveKit identity of the publisher; debugging only, not used for lookup.
    #[serde(default)]
    pub participant_identity: Option<String>,
    pub track_id: String,
    pub room_name: String,
}

pub trait HasArtifactMeta {
    fn session_id(&self) -> Option<&str>;
    fn topic(&self) -> &str;
    fn kind(&self) -> ArtifactKind;
    fn provider(&self) -> &str;
    fn timestamp_utc(&self) -> chrono::DateTime<chrono::Utc>;
    fn participant_id(&self) -> &str;
    fn participant_identity(&self) -> Option<&str>;
    fn track_id(&self) -> &str;
    fn room_name(&self) -> &str;
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRedisValue, ToRedisArgs, TS)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct TranscriptArtifact {
    #[serde(flatten)]
    #[ts(flatten)]
    pub base: BaseArtifact,
    pub audio_start_time: f64,
    pub audio_end_time: f64,
    pub track_timestamp_start: Option<f64>,
    pub track_timestamp_end: Option<f64>,
    pub track_timestamp_start_utc: Option<chrono::DateTime<chrono::Utc>>,
    pub track_timestamp_end_utc: Option<chrono::DateTime<chrono::Utc>>,
    pub transcript: String,
    pub confidence: f32,
    pub is_final: bool,
    pub language_code: String,
    #[serde(default)]
    pub detected_language: Option<String>,
    #[serde(default)]
    pub speaker_label: Option<String>,
    #[serde(default)]
    pub channel: Option<String>,
    pub words: Vec<WordInfo>,
}

impl HasArtifactMeta for TranscriptArtifact {
    fn session_id(&self) -> Option<&str> {
        self.base.session_id.as_deref()
    }

    fn topic(&self) -> &str {
        &self.base.topic
    }

    fn kind(&self) -> ArtifactKind {
        self.base.kind.clone()
    }

    fn provider(&self) -> &str {
        &self.base.provider
    }

    fn timestamp_utc(&self) -> chrono::DateTime<chrono::Utc> {
        self.base.timestamp_utc
    }

    fn participant_id(&self) -> &str {
        &self.base.participant_id
    }

    fn participant_identity(&self) -> Option<&str> {
        self.base.participant_identity.as_deref()
    }

    fn track_id(&self) -> &str {
        &self.base.track_id
    }

    fn room_name(&self) -> &str {
        &self.base.room_name
    }
}

/// Any artifact received on an artifacts topic, dispatched on its `kind` field.
///
/// Serializes transparently as the inner artifact (which already carries `kind`).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(untagged)]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub enum Artifact {
    Transcript(TranscriptArtifact),
}

impl<'de> Deserialize<'de> for Artifact {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Buffer once so `kind` can be read before choosing the concrete type;
        // `kind` stays in the value because `BaseArtifact` needs it too.
        let value = serde_json::Value::deserialize(deserializer)?;
        let kind = value
            .get("kind")
            .ok_or_else(|| D::Error::missing_field("kind"))?;
        match ArtifactKind::deserialize(kind).map_err(D::Error::custom)? {
            ArtifactKind::Transcript => TranscriptArtifact::deserialize(value)
                .map(Artifact::Transcript)
                .map_err(D::Error::custom),
        }
    }
}

impl Artifact {
    pub fn base(&self) -> &BaseArtifact {
        match self {
            Artifact::Transcript(t) => &t.base,
        }
    }

    /// Time used to order and range-query this artifact: speech start for transcripts, else publish time.
    pub fn score_timestamp(&self) -> chrono::DateTime<chrono::Utc> {
        match self {
            Artifact::Transcript(t) => t.track_timestamp_start_utc.unwrap_or(t.base.timestamp_utc),
        }
    }

    pub fn set_session_id(&mut self, session_id: String) {
        match self {
            Artifact::Transcript(t) => t.base.session_id = Some(session_id),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptArtifactRequest {
    pub participant_id: String,
    pub start_timestamp: Option<f64>,
    pub end_timestamp: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct NewSyncFlowSession {
    pub session_id: String,
    pub livekit_server_url: String,
    pub livekit_room_name: String,
    pub join_token: String,
    pub participant_id: String,
    pub participant_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub enum ClaimToken {
    InProcess,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Claim {
    pub session: NewSyncFlowSession,
    pub token: ClaimToken,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub enum SessionStatus {
    /// Session published to Redis Stream, waiting for worker to claim.
    Queued,
    /// Worker claimed session, connecting to LiveKit.
    Launching,
    /// Connected to LiveKit room.
    Launched,
    /// Actively processing artifacts.
    Running,
    /// Session ended normally.
    Stopped,
    /// Session ended with error.
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../web/src/lib/api/bindings/")]
pub struct SessionRecord {
    pub session_id: String,
    pub status: SessionStatus,
    pub livekit_server_url: String,
    pub participant_id: String,
    pub participant_name: Option<String>,
    pub launch_mode: String,
    pub started_at: i64,
    pub ended_at: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRANSCRIPT_PAYLOAD: &str = r#"{"topic":"agent-artifacts","kind":"transcript","provider":"aws-transcribe","timestamp_utc":"2026-09-23T18:12:06.178707Z","participant_id":"umesh","track_id":"TR_AMAzbWHo6mkApq","room_name":"SyncFlowListener9","audio_start_time":291.7507433414459,"audio_end_time":292.0507433414459,"track_timestamp_start":291750743,"track_timestamp_end":292050743,"track_timestamp_start_utc":"2026-09-23T18:12:05.903214Z","track_timestamp_end_utc":"2026-09-23T18:12:06.203214Z","transcript":"I","confidence":0.0342,"is_final":true,"language_code":"en-US","detected_language":null,"speaker_label":"1","channel":null,"words":[{"word":"I","start_time":290.86600166893004,"end_time":291.3260016689301,"confidence":0.0342}]}"#;

    #[test]
    fn dispatches_transcript_on_kind() {
        let artifact: Artifact = serde_json::from_str(TRANSCRIPT_PAYLOAD).unwrap();
        let Artifact::Transcript(t) = &artifact;
        assert_eq!(t.base.kind, ArtifactKind::Transcript);
        assert_eq!(t.base.participant_id, "umesh");
        assert_eq!(t.speaker_label.as_deref(), Some("1"));
        assert_eq!(t.words.len(), 1);
    }

    #[test]
    fn round_trips() {
        let artifact: Artifact = serde_json::from_str(TRANSCRIPT_PAYLOAD).unwrap();
        let json = serde_json::to_string(&artifact).unwrap();
        let again: Artifact = serde_json::from_str(&json).unwrap();
        assert_eq!(again.base().track_id, "TR_AMAzbWHo6mkApq");
    }

    #[test]
    fn participant_identity_defaults_to_none() {
        let artifact: Artifact = serde_json::from_str(TRANSCRIPT_PAYLOAD).unwrap();
        assert_eq!(artifact.base().participant_identity, None);
    }

    #[test]
    fn participant_identity_round_trips_separately_from_id() {
        let payload = TRANSCRIPT_PAYLOAD.replace(
            r#""participant_id":"umesh","#,
            r#""participant_id":"umesh","participant_identity":"PA_xyz","#,
        );
        let artifact: Artifact = serde_json::from_str(&payload).unwrap();
        let json = serde_json::to_string(&artifact).unwrap();
        let Artifact::Transcript(t) = serde_json::from_str::<Artifact>(&json).unwrap();
        assert_eq!(t.participant_identity(), Some("PA_xyz"));
        assert_eq!(t.participant_id(), "umesh");
    }

    #[test]
    fn transcript_scores_by_track_start() {
        let artifact: Artifact = serde_json::from_str(TRANSCRIPT_PAYLOAD).unwrap();
        assert_eq!(
            artifact.score_timestamp().to_rfc3339(),
            "2026-09-23T18:12:05.903214+00:00"
        );
    }

    #[test]
    fn transcript_score_falls_back_to_timestamp_utc() {
        let payload = TRANSCRIPT_PAYLOAD.replace(
            r#""track_timestamp_start_utc":"2026-09-23T18:12:05.903214Z""#,
            r#""track_timestamp_start_utc":null"#,
        );
        let artifact: Artifact = serde_json::from_str(&payload).unwrap();
        assert_eq!(artifact.score_timestamp(), artifact.base().timestamp_utc);
    }

    #[test]
    fn rejects_unknown_kind() {
        let payload = TRANSCRIPT_PAYLOAD.replace(r#""kind":"transcript""#, r#""kind":"summary""#);
        let err = serde_json::from_str::<Artifact>(&payload).unwrap_err();
        assert!(
            err.to_string().contains("unknown variant `summary`"),
            "{err}"
        );
    }

    #[test]
    fn rejects_missing_kind() {
        let payload = TRANSCRIPT_PAYLOAD.replace(r#""kind":"transcript","#, "");
        assert!(serde_json::from_str::<Artifact>(&payload).is_err());
    }
}

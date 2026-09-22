use redis_macros::{FromRedisValue, ToRedisArgs};
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, FromRedisValue, ToRedisArgs,
)]
#[derive(Default)]
pub enum ArtifactKind {
    #[default]
    Transcript,
}


#[derive(Debug, Clone, Serialize, Deserialize, FromRedisValue, ToRedisArgs)]
pub struct WordInfo {
    pub word: String,
    pub start_time: f64,
    pub end_time: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRedisValue, ToRedisArgs)]
pub struct BaseArtifact {
    pub topic: String,
    pub kind: ArtifactKind,
    pub provider: String,
    pub timestamp_utc: chrono::DateTime<chrono::Utc>,
    pub participant_id: String,
    pub track_id: String,
    pub room_name: String,
}

pub trait HasArtifactMeta {
    fn topic(&self) -> &str;
    fn kind(&self) -> ArtifactKind;
    fn provider(&self) -> &str;
    fn timestamp_utc(&self) -> chrono::DateTime<chrono::Utc>;
    fn participant_id(&self) -> &str;
    fn track_id(&self) -> &str;
    fn room_name(&self) -> &str;
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRedisValue, ToRedisArgs)]
pub struct TranscriptArtifact {
    #[serde(flatten)]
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
    pub words: Vec<WordInfo>,
}

impl HasArtifactMeta for TranscriptArtifact {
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

    fn track_id(&self) -> &str {
        &self.base.track_id
    }

    fn room_name(&self) -> &str {
        &self.base.room_name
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
